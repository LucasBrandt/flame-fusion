// An Option that is looked at right where it is made need not be made at all: Ruby has nil. `while let
// Some(x) = list.pop()` becomes `while (x = list.pop)`, and `map.get(k)?` becomes `map[k] || (return None)`.
// This is for the methods of std that programs call all the time, and for items that are never nil or false.
use crate::ast::*;
use crate::codegen::Gen;
use crate::infer::*;
use crate::names::*;
use crate::places::plain;

// `or_default` comes with marks for where it is called. If nothing in it can fail, nobody will ask.
fn placeless(s: &str) -> String {
    let bare = plain(s);
    let key = last_call(&bare).and_then(|(dot, _, _)| last_call(&bare[..dot])).and_then(|(_, _, key)| key);
    let calm = key.is_some_and(|k| k.chars().all(|c| c.is_ascii_alphanumeric() || "@_., []".contains(c)) && !k.contains("unwrap"));
    if calm { bare } else { s.to_string() }
}

// What this is a copy of.
pub fn copied_from(copy: &str) -> Option<&str> {
    copy.strip_suffix(".deep_dup").or_else(|| copy.strip_suffix(".flat_dup"))
}

// The last call in a chain of them, `a.b(c).d(e)`: where its dot is, its name, and what is in the parentheses.
pub fn last_call(s: &str) -> Option<(usize, &str, Option<&str>)> {
    let (mut depth, mut quoted, mut escaped, mut dot) = (0, false, false, None);
    for (i, c) in s.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match c {
            '\n' => return None,
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            _ if quoted => {}
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ' ' if depth == 0 => return None,
            '.' if depth == 0 => dot = Some(i),
            _ => {}
        }
    }
    let dot = dot.filter(|_| !quoted && depth == 0)?;
    let rest = &s[dot + 1..];
    let Some(at) = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '?')) else {
        return Some((dot, rest, None));
    };
    // (With one pair of parentheses after the name, and nothing after that.)
    let args = rest[at..].strip_prefix('(')?.strip_suffix(')')?;
    let (mut depth, mut quoted, mut escaped) = (0, false, false);
    for c in args.chars() {
        match c {
            _ if escaped => escaped = false,
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            _ if quoted => {}
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        if depth < 0 {
            return None;
        }
    }
    Some((dot, &rest[..at], Some(args)))
}

impl Gen {
    // Is the Ruby object for this always something that counts as true?
    fn is_something(&self, t: &Ty) -> bool {
        let t = strip(&self.cx.full(t));
        let n = con_name(&t);
        match &t {
            Ty::Con(_, args) if ["Rc", "Box"].contains(&n.as_str()) => args.first().is_some_and(|x| self.is_something(x)),
            Ty::Con(_, _) => {
                is_int(&n) || is_float(&n) || self.cx.structs.contains_key(&n) && !self.cx.structs[&n].is_union || self.cx.enums.contains_key(&n) && self.cx.is_user(&n)
                    || ["char", "str", "String", "tuple", "Vec", "Array", "VecDeque", "HashMap", "HashSet", "BTreeMap", "BTreeSet", "PathBuf"].contains(&n.as_str()) || is_slice(&t)
            }
            _ => false,
        }
    }

    // Does this give an Option that `or_nil` knows how to do without?
    pub fn may_be_nil(&self, e: &Expr) -> bool {
        let ExprKind::Method(_, name, _, args) = &e.kind else {
            return false;
        };
        let known = match name.as_str() {
            "pop" | "pop_back" | "pop_front" | "first" | "last" | "front" | "back" | "next" | "peek" | "copied" | "cloned" | "checked_add" | "checked_sub" | "checked_mul" => true,
            "get" => args.len() == 1,
            _ => false,
        };
        known && !self.is_own_method(e) && con_name(&self.own_ty(e)) == "Option" && self.is_something(&payload(&self.own_ty(e))[0])
    }

    // `v.pop_opt` => `v.pop`, for the text of `e`.
    pub fn or_nil(&self, e: &Expr, s: &str) -> Option<String> {
        if !self.may_be_nil(e) {
            return None;
        }
        let ExprKind::Method(recv, name, _, args) = &e.kind else {
            return None;
        };
        let (dot, called, given) = last_call(s)?;
        if let (true, "checked", Some(given)) = (name.starts_with("checked_") && s[..dot].starts_with("Rust"), called, given) {
            let (x, t) = given.rsplit_once(", :")?;
            return if is_int(t) { Some(format!("{}.{}?", atom(x), t)) } else { None };
        }
        let of = self.cx.full(&self.cx.res[&e.id].recv);
        let n = con_name(&strip(&of));
        if name == "copied" || name == "cloned" {
            let t = self.cx.full(&payload(&self.own_ty(e))[0]);
            let plain = is_int(&con_name(&t)) || is_con(&t, "char") || is_con(&t, "f64");
            return if called == "deep_dup" && plain && given.is_none() { self.or_nil(recv, &s[..dot]) } else { None };
        }
        let list = is_slice(&strip(&of)) || ["Vec", "Array", "VecDeque"].contains(&n.as_str());
        let new = match (called, given) {
            ("pop_opt", None) if list => "pop".to_string(),
            ("shift_opt", None) if list => "shift".to_string(),
            ("first_opt", None) if list => "first".to_string(),
            ("last_opt", None) if list => "last".to_string(),
            ("get", Some(i)) if list && con_name(&self.ty(&args[0])) == "usize" => format!("at_or_nil({})", i),
            ("get", Some(k)) if n == "HashMap" => return Some(format!("{}[{}]", &s[..dot], k)),
            ("next" | "peek", None) if ["Iter", "Peekable"].contains(&n.as_str()) => format!("{}_or_nil", called),
            _ => return None,
        };
        Some(format!("{}.{}", &s[..dot], new))
    }

    // What becomes of `list.pop().unwrap()` and the like.
    pub fn without_option(&self, recv: &Expr, name: &str, args: &Vec<Expr>, s: String) -> String {
        if !["unwrap", "expect", "unwrap_or", "is_some", "is_none"].contains(&name) || !self.may_be_nil(recv) {
            return s;
        }
        let Some((dot, called, given)) = last_call(&s) else {
            return s;
        };
        let Some(item) = self.or_nil(recv, &s[..dot]) else {
            return s;
        };
        let simple = args.first().is_some_and(|x| matches!(&x.kind, ExprKind::Int(_, _) | ExprKind::Str(_) | ExprKind::Char(_) | ExprKind::Float(_)) || matches!(&x.kind, ExprKind::Path(p) if p.segs.len() == 1 && self.variable(p).is_some()));
        match (called, given) {
            ("unwrap", None) => format!("({} || None.unwrap)", item),
            ("expect", Some(why)) if simple => format!("({} || None.expect({}))", item, why),
            ("unwrap_or", Some(other)) if simple => format!("({} || {})", item, atom(other)),
            ("some?", None) => format!("!{}.nil?", item),
            ("none?", None) => format!("{}.nil?", item),
            _ => s,
        }
    }

    // `map.entry(k).or_insert(Vec::new())`, for something that is not nil: `(map[k] ||= [])`.
    pub fn without_entry(&self, e: &Expr, s: String) -> String {
        if self.asks_capacity {
            return s; // it grows by way of `entry`
        }
        let bare = placeless(&s);
        let Some((map, key, value)) = self.entry_in(e, &bare, "or_insert") else {
            return s;
        };
        if ["[]", "{}", "+\"\""].contains(&value) { format!("({}[{}] ||= {})", map, key, value) } else { s }
    }

    // The map, the key and the value in the text of `map.entry(k).or_insert(v)`.
    fn entry_in<'a>(&self, e: &Expr, s: &'a str, called: &str) -> Option<(&'a str, &'a str, &'a str)> {
        let ExprKind::Method(entry, name, _, _) = &e.kind else {
            return None;
        };
        let ExprKind::Method(map, first, _, _) = &entry.kind else {
            return None;
        };
        if first != "entry" || !["or_insert", "or_default", "or_insert_with"].contains(&name.as_str()) || self.is_own_method(e) || self.is_own_method(entry) {
            return None;
        }
        // How often keys are looked at, and which, may show if their type is one of the program's.
        let of = self.ty(map);
        let quiet = |t: &Ty| scalar(t) || ["str", "String"].contains(&con_name(t).as_str());
        let plain = payload(&of).first().map(|k| strip(&self.cx.full(k))).is_some_and(|k| quiet(&k) || con_name(&k) == "tuple" && payload(&k).iter().all(|t| quiet(&strip(&self.cx.full(t)))));
        if !["HashMap", "BTreeMap"].contains(&con_name(&of).as_str()) || !plain {
            return None;
        }
        let (dot, last, value) = last_call(s)?;
        let (from, before, key) = last_call(&s[..dot])?;
        if last == called && before == "entry" { Some((&s[..from], key?, value?)) } else { None }
    }

    // `*map.entry(k).or_insert(0) += n`: the map, the key and what is there for sure when that is added.
    pub fn counted_in(&mut self, place: &Expr, op: &str, added: &Expr, cell: &str) -> Option<(String, String, String)> {
        let ExprKind::Unary(star, inner) = &place.kind else {
            return None;
        };
        let t = self.own_ty(place);
        if star != "*" || !(is_int(&con_name(&t)) || is_con(&t, "f64")) || self.disturbs(added) {
            return None;
        }
        // (A number that has an address is still only counted here.)
        let mut cell = placeless(cell);
        if let Some((of, _)) = cell.strip_prefix("Rust::Ptr.of(").and_then(|s| s.strip_suffix(").cell")).and_then(|s| s.rsplit_once(", Rust::T::")) {
            cell = placeless(of);
        }
        let (map, key, value) = self.entry_in(inner, &cell, "or_insert_ref")?;
        if !self.asks_capacity && !map.chars().all(|c| c.is_ascii_alphanumeric() || "@_.".contains(c)) {
            return None; // it is looked at twice
        }
        // Nothing to say about a sum that is too large before there is anything in the map.
        let fine = value == "0" && ["+", "|", "^"].contains(&op) || value == "1" && op == "*" || value == "0.0";
        let ExprKind::Method(entry, _, _, _) = &inner.kind else {
            return None;
        };
        let calm = matches!(&entry.kind, ExprKind::Method(_, _, _, args) if !self.disturbs(&args[0]));
        if fine && calm { Some((map.to_string(), key.to_string(), value.to_string())) } else { None }
    }

    // `list.get(i)`, for items that hold something with an address of its own: they have to know where they are.
    pub fn get_linked(&mut self, recv: &Expr, args: &Vec<Expr>, s: String) -> String {
        let of = self.ty(recv);
        if !(is_slice(&of) || ["Vec", "Array"].contains(&con_name(&of).as_str())) || con_name(&self.ty(&args[0])) != "usize" {
            return s;
        }
        let item = self.cx.full(&payload(&of)[0]);
        if !self.holds_placed(&item, 0) {
            return s;
        }
        match last_call(&s) {
            Some((dot, "get", Some(i))) => {
                let (list, i) = (s[..dot].to_string(), i.to_string());
                format!("Rust.linked_get({}, {}, {})", list, i, self.type_ref(&item))
            }
            _ => s,
        }
    }
}
