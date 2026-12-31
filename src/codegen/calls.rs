// Paths and calls of functions, and the templates of std.rsi: see `fill`.
use super::*;

const CALLS: [char; 8] = ['\u{1}', '(', '{', '=', '#', '!', '\n', '\\'];
const HOLES: [char; 2] = ['$', '%'];

// A simple argument makes for simpler Ruby: evaluating it early does no harm, and a literal
// rules out the awkward cases some integer methods have to check for.
pub(super) fn with_literal(sig: &Sig, arg: &str) -> String {
    let known = sig.owner == "Int" && is_digits(arg) && arg.len() < 3 && arg != "0";
    match sig.name.as_str() {
        "then_some" if is_digits(arg) => "($0 ? Some[$1] : None)",
        "pow" if known => "($0 ** $1).$S",
        "rem_euclid" | "wrapping_rem_euclid" if known => "($0 % $1)",
        "div_euclid" if known => "$0.div($1)",
        _ => &sig.rb,
    }
    .to_string()
}

// What Ruby's `pack` calls the integers that it knows.
fn pack_code(name: &str) -> Option<char> {
    let code = match int_bits(name) {
        16 => 'S',
        32 => 'L',
        64 => 'Q',
        _ => return None,
    };
    is_int(name).then_some(if is_signed(name) { code.to_ascii_lowercase() } else { code })
}

// Ruby is fussier about underscores, and takes a leading zero for octal.
pub(super) fn ruby_number(text: &str) -> String {
    let odd = text.contains("__") || text.contains("_.") || text.contains("_e") || text.contains("e_") || text.contains("._");
    let s = if odd || text[1..].starts_with("b_") || text[1..].starts_with("x_") || text[1..].starts_with("o_") { text.replace("_", "") } else { text.to_string() };
    let plain = s.trim_start_matches(|c| c == '0' || c == '_');
    if s.starts_with('0') && plain.starts_with(|c: char| c.is_ascii_digit()) {
        plain.to_string()
    } else if s.len() > 1 && (plain.is_empty() || (plain.starts_with(['.', 'e']) && s.starts_with("00"))) {
        format!("0{}", plain)
    } else {
        s
    }
}

// "$C([], $1)" -> "[]"
pub(super) fn in_turn(first: &str, then: String) -> String {
    if first.is_empty() { then } else { format!("({}{})", first, then) }
}

// How a template treats the order its arguments are written in.
#[derive(Clone, Copy, PartialEq)]
pub enum Order {
    Plain,
    Swapped, // the other way round, but each of them once
    Inside,  // in a block, whose own variables may have the same names
    Loose,   // more than once, not at all, or only sometimes
}

pub(super) fn template_order(sig: &Sig) -> Order {
    let rb = &sig.rb;
    if rb.is_empty() || rb.starts_with(['=', '?']) || rb.starts_with("$C") || rb.starts_with("$H") {
        return Order::Plain;
    }
    let mut seen: Vec<usize> = Vec::new();
    for part in rb.split(&HOLES).skip(1) {
        if let Some(k) = part.chars().next().and_then(|c| c.to_digit(10)) {
            seen.push(k as usize);
        }
    }
    let first = if sig.self_kind == SelfKind::Static { 1 } else { 0 };
    let last = sig.params.iter().filter(|t| !is_fn(t)).count();
    let once = (first..last + 1).all(|k| seen.iter().filter(|x| **x == k).count() == 1);
    if rb.contains("{ |") && last > 0 {
        return Order::Inside;
    }
    if !once || rb.contains("? %") {
        return Order::Loose;
    }
    if (1..seen.len()).any(|i| seen[i] < seen[i - 1]) { Order::Swapped } else { Order::Plain }
}

pub(super) fn split_capacity(rb: &str) -> (String, String) {
    let inner = &rb[3..rb.len() - 1];
    let at = inner.rfind(", $1").unwrap();
    (inner[..at].to_string(), inner[at..].to_string())
}

pub(super) fn instruction_in(body: &Block) -> Option<String> {
    let mut found = None;
    walk_block(body, &mut |e| {
        if let ExprKind::Path(p) = &e.kind {
            if p.canon.len() > 2 && p.canon[0] == "arch" {
                found = Some(p.canon[p.canon.len() - 1].clone());
            }
        }
    });
    found
}

// Is the `$1` at `i` of a template all there is between two commas or brackets?
pub(super) fn stands_alone(t: &[char], i: usize) -> bool {
    let before: Vec<char> = t[..i].iter().rev().filter(|c| **c != ' ').take(2).copied().collect();
    let after = t[i + 2..].iter().find(|c| **c != ' ');
    let opens = match before.as_slice() {
        [] => true,
        ['=', other, ..] => !"=<>!".contains(*other),
        [c, ..] => "([{|,:;".contains(*c),
    };
    opens && after.is_none_or(|c| ")]},;\"".contains(*c))
}

// The TypeId of a type that is not told apart from all others is only good for what is no such type.
impl Gen {
    pub(super) fn type_id(&self, t: &Ty) -> String {
        let t = &self.cx.only_written(t);
        let shown = self.known_by(t);
        let doubt = match unclear(t, false) {
            Some(what) => format!(", \"{}\"", what),
            None if self.cx.mixes_code(t) => ", \"one of several functions\"".to_string(),
            None => String::new(),
        };
        format!("Rust::TypeId.new({:?}{})", shown, doubt)
    }

    // The same where a value says whose it is: that value is still made.
    pub(super) fn id_after(&self, made: &str, t: &Ty) -> String {
        let id = self.type_id(t);
        if made.contains(['(', '[', ' ']) { format!("({}; {})", made, id) } else { id }
    }

    // `<A as Any>::type_id(&a)` and `Any::type_id(&a)`, with what is given.
    fn id_by_path(&self, c: &Callee, recv: &str, given: &Ty) -> String {
        let t = match given {
            _ if !is_con(&c.self_ty, "Any") => c.self_ty.clone(),
            Ty::Ref(x) | Ty::RefMut(x) => (**x).clone(),
            _ => given.clone(),
        };
        if is_dyn(&t) { format!("{}.type_id", atom(recv)) } else { self.id_after(recv, &t) }
    }

    // What a type is called where programs compare types.
    pub fn known_by(&self, t: &Ty) -> String {
        if is_vague(t, &self.cx.homes) {
            finer(NAMED);
        }
        show(&identity(&with_nevers(t)))
    }

    // `u8::MAX`, `f64::EPSILON`, `f32::consts::PI`
    pub(super) fn std_const(&mut self, e: &Expr, real: &str, written: &str, last: &str) -> Option<String> {
        if is_int(real) && ["MAX", "MIN", "BITS"].contains(&last) {
            return Some(int_const(real, last));
        }
        if written == "consts" && ["OS", "ARCH", "FAMILY"].contains(&last) {
            return Some(format!("Rust::{}", last));
        }
        if is_float(real) || written == "consts" {
            let single = real == "f32" || con_name(&self.ty(e)) == "f32";
            let whole = float_limit(single, last);
            if !whole.is_empty() {
                return Some(whole.to_string());
            }
            let s = float_const(single, last);
            if !s.is_empty() {
                return Some(if single { format!("{}.f32", atom(s)) } else { s.to_string() });
            }
        }
        match (real, last) {
            ("char", "UNICODE_VERSION") => Some("Tuple[18, 0, 0]".to_string()),
            ("char", "MAX_LEN_UTF8") => Some("4".to_string()),
            ("char", "MAX_LEN_UTF16") => Some("2".to_string()),
            ("char", "REPLACEMENT_CHARACTER") => Some(":\"\u{FFFD}\"".to_string()),
            ("char", "MIN") => Some(":\"\\0\"".to_string()),
            ("char", "MAX") => Some(":\"\\u{10FFFF}\"".to_string()),
            _ => None,
        }
    }

    pub(super) fn path_const(&mut self, e: &Expr, p: &Path) -> String {
        let last = p.canon[p.canon.len() - 1].clone();
        if p.canon.len() < 2 {
            if self.cx.consts.contains_key(&last) {
                return self.const_ref(&last, None);
            }
            die(e.line, &format!("cannot find `{}`", last));
        }
        let written = p.canon[p.canon.len() - 2].clone();
        let owner = match &p.owner {
            Some(t) => self.cx.lower(t),
            None => self.cx.lower(&Ty::Con(written.clone(), p.owner_gens.clone())),
        };
        let real = con_name(&owner);
        // Not if a trait of the program's was asked, see `Cx::path`.
        if !self.cx.const_res.contains_key(&e.id) {
            if let Some(s) = self.std_const(e, &real, &written, &last) {
                return s;
            }
        }
        let at = match self.cx.const_res.get(&e.id) {
            Some((at, t)) => Some((ConstAt { asked: at.asked.iter().map(|a| self.cx.full(a)).collect(), ..at.clone() }, self.cx.full_own(t))),
            None => self.cx.const_at(&owner, &last, None, e.id).map(|at| (at, self.cx.full_own(&owner))),
        };
        if let Some((at, t)) = at {
            self.tell_twin_consts(&at, &last);
            return self.const_ref(&at.key.clone(), Some((at, t)));
        }
        if self.cx.consts.contains_key(&last) {
            return self.const_ref(&last, None);
        }
        die(e.line, &format!("cannot find `{}`", p.segs.join("::")))
    }

    pub(super) fn mentioned(&mut self, e: &Expr, p: &Path, s: String) -> String {
        if self.only_test_with != e.id && self.is_new_each_time(p, e) {
            let t = self.own_ty(e);
            self.const_value(&s, &t)
        } else {
            s
        }
    }

    pub(super) fn path(&mut self, e: &Expr, p: &Path) -> String {
        if let Some(x) = self.cx.spelled.get(&e.id).cloned() {
            return self.expr(&x);
        }
        let n = p.canon.len();
        if n > 1 && p.canon[n - 2] == "Box" && ["new", "pin", "from"].contains(&p.canon[n - 1].as_str()) && !self.cx.calls.contains_key(&e.id) {
            let copy = match self.own_ty(e) {
                Ty::Fn(ps, r) if ps.len() == 1 && p.canon[n - 1] == "from" => self.owned_list("x", &ps[0], &strip(&r)),
                _ => None,
            };
            let made = copy.unwrap_or("x".to_string());
            return format!("->(x) {{ {} }}", match self.own_ty(e) { Ty::Fn(_, r) => self.boxed_up(made, &self.cx.full(&r)), _ => made });
        }
        if p.segs.len() == 1 {
            if p.is_self() {
                let n = self.self_name.clone();
                self.used.push(n.clone());
                return n;
            }
            if let Some(n) = self.variable(p) {
                self.used.push(n.clone());
                return n;
            }
            if let Some(n) = self.cx.env.get(&p.canon[0]).map(con_name) {
                if n.starts_with('#') {
                    let v = n[1..].to_string();
                    return match self.cx.const_tys.get(&p.canon[0]).map(con_name).as_deref() {
                        Some("bool") => if v == "0" || v == "false" { "false" } else { "true" }.to_string(),
                        Some("char") => char_lit(char::from_u32(v.parse().unwrap()).unwrap()),
                        _ => v,
                    };
                }
            }
        }
        if let Some(c) = self.cx.calls.get(&e.id).cloned() {
            let c = self.cx.close(&c);
            let sig = self.cx.sigs[c.sig].clone();
            let tracked = self.is_tracked(c.sig);
            if sig.owner.is_empty() && sig.user && !tracked {
                return format!("method(:{})", self.name_ref(&c));
            }
            self.sites.here = self.mark_value(e, tracked);
            let extra = if sig.self_kind == SelfKind::Static { 0 } else { 1 };
            let mut names: Vec<String> = (0..sig.params.len() + extra).map(|i| format!("a{}", i + 1)).collect();
            if self.cx.defs[c.sig].rest.is_some() {
                names.push("*rest".to_string());
            }
            let ret = match self.own_ty(e) {
                Ty::Fn(_, r) => *r,
                _ => unit(),
            };
            let body = if extra == 1 {
                let mut args = names[1..].to_vec();
                let mut recv = names[0].clone();
                let nested = sig.user && self.uses_me(&c) && self.nested_cells(&c);
                if nested {
                    args.insert(0, "me".to_string());
                    recv = "x".to_string();
                } else if sig.user && self.uses_me(&c) {
                    args.insert(0, recv.clone());
                    recv = format!("{}.v", recv);
                }
                let from = match self.own_ty(e) {
                    Ty::Fn(ps, _) if !ps.is_empty() => ps[0].clone(),
                    _ => unit(),
                };
                if !(sig.user && self.uses_me(&c)) && matches!(&from, Ty::Ref(x) if self.is_placed(x)) {
                    recv = self.step(recv, &from); // a reference that knows its place
                }
                if sig.name == "type_id" && !sig.user {
                    let given = match self.cx.exact(&self.cx.types[e.id]) {
                        Ty::Fn(ps, _) if !ps.is_empty() => ps[0].clone(),
                        _ => from,
                    };
                    self.id_by_path(&c, &recv, &given)
                } else if sig.name == "into" && !sig.user {
                    // Nobody has a str or a slice by itself.
                    let from = if con_name(&from) == "str" || is_slice(&from) { ref_to(from) } else { from };
                    self.convert(&recv, &from, &ret, e.line)
                } else if nested {
                    format!("{}({}) {{ |x, me| {} }}", crate::program::on(&c), names[0], self.call_path(&c, &recv, &from, &args, &ret, e.line))
                } else {
                    self.call_path(&c, &recv, &from, &args, &ret, e.line)
                }
            } else {
                let mut args = names.clone();
                if let (true, Ty::Fn(ps, _)) = (sig.name == "from" && !sig.user && names.len() == 1, self.own_ty(e)) {
                    args[0] = self.owned_list(&names[0], &ps[0], &ret).unwrap_or(args[0].clone());
                }
                self.static_call(&c, &args, &ret, e.line)
            };
            let body = self.sites.finish(body);
            return self.fn_item(&c, format!("->({}) {{ {} }}", names.join(", "), body));
        }
        if p.owner.is_none() {
            if let Some(c) = self.cx.value_ctor(&p.canon) {
                let t = match self.own_ty(e) {
                    Ty::Fn(_, r) => *r,
                    other => other,
                };
                if is_range(&t) {
                    return "(nil..)".to_string();
                }
                if is_con(&t, "PhantomData") {
                    return self.phantom(&t);
                }
                let name = self.ctor_name(&t, &c.variant, true);
                return match c.shape {
                    Shape::Tuple => {
                        let names: Vec<String> = (0..c.fields.len()).map(|i| format!("a{}", i + 1)).collect();
                        let ctor = Callee { sig: 0, args: Vec::new(), self_ty: t };
                        self.fn_item(&ctor, format!("->({}) {{ {}[{}] }}", names.join(", "), name, names.join(", ")))
                    }
                    _ => if c.variant.is_empty() { format!("{}[]", name) } else { name },
                };
            }
        }
        let name = self.path_const(e, p);
        self.mentioned(e, p, name)
    }

    // A function used as a value, where Ruby has none. It is the same one wherever it is mentioned, if
    // somebody could tell: a program that compares functions, or looks at their addresses.
    pub(super) fn fn_item(&mut self, c: &Callee, code: String) -> String {
        self.fn_items = true;
        if !self.found.is_known_for_all("functions") {
            return code;
        }
        let key = format!("{} {} {:?} {}", c.sig, show(&identity(&c.self_ty)), c.args.iter().map(|a| show(&identity(a))).collect::<Vec<_>>(), plain(&code));
        let n = self.same_fns.len();
        let n = *self.same_fns.entry(key).or_insert(n);
        format!("Rust.known_fn({}) {{ {} }}", n, code)
    }

    // A template that makes one of std's own types needs its class to be there.
    pub(super) fn note_types(&mut self, t: &Ty) {
        match t {
            Ty::Ref(x) | Ty::RefMut(x) => self.note_types(x),
            Ty::Con(n, args) => {
                for a in args {
                    self.note_types(a);
                }
                if is_lib(n) && self.cx.is_user(n) {
                    self.class_ref(t);
                }
            }
            _ => {}
        }
    }

    // Something of std's that moves values with Cells in them about: a pointer into such a Cell stays where it is.
    // `all` are its operands, which get names, and `call` writes the call with those.
    pub(super) fn staying(&mut self, sig: &Sig, callee: &Callee, all: Vec<String>, call: &mut dyn FnMut(&mut Self, Vec<String>) -> String) -> Option<String> {
        if !self.cx.low || sig.user || self.moves_about {
            return None;
        }
        const LISTS: [&str; 24] = [
            "swap", "reverse", "rotate_left", "rotate_right", "swap_with_slice", "sort", "sort_by", "sort_by_key", "sort_by_cached_key", "sort_unstable", "sort_unstable_by",
            "sort_unstable_by_key", "fill", "fill_with", "remove", "swap_remove", "insert", "retain", "retain_mut", "dedup", "dedup_by", "dedup_by_key", "select_nth_unstable", "select_nth_unstable_by",
        ];
        let (count, kind) = match (sig.owner.as_str(), sig.name.as_str()) {
            ("mem", "swap") => (2, ":place"),
            ("mem", "replace" | "take") => (1, ":place"),
            ("Cell" | "RefCell", "swap") => (2, ":inside"),
            ("Cell" | "RefCell" | "UnsafeCell", "set" | "replace" | "take" | "update" | "replace_with") => (1, ":inside"),
            ("Vec", "swap_with_slice") => (2, ":items"),
            ("Vec", name) if LISTS.contains(&name) => (1, ":items"),
            _ => return None,
        };
        let of = if sig.owner == "mem" { self.cx.exact(callee.args.first()?) } else { payload(&strip(&self.cx.exact(&callee.self_ty))).first()?.clone() };
        if !self.has_cells(&of) {
            return None;
        }
        let text = all.join(" ");
        // The list itself, and not `list.tidy`, which only drops what goes.
        let first = strip_parens(&all[0]);
        let at = first.rfind(".tidy").filter(|i| kind == ":items" && (first.ends_with(".tidy") || first[*i..].starts_with(".tidy(") && first.ends_with(')'))).unwrap_or(first.len());
        let names: Vec<String> = (0..all.len()).map(|i| free_name(&format!("x{}", i), &text)).collect();
        self.moves_about = true;
        let mut inside = names.clone();
        inside[0].push_str(&first[at..]);
        let done = call(self, inside);
        self.moves_about = false;
        let mut values: Vec<String> = all.iter().map(|a| strip_parens(a)).collect();
        values[0].truncate(at);
        Some(format!("Rust::Mem.staying({}, {}, {}, {}) {{ |{}| {} }}", self.type_ref(&of), kind, count, values.join(", "), names.join(", "), done))
    }

    // Every argument is evaluated once, and in order. Where the template does not see to that, those
    // it matters for go into variables first: what to write before the call, and the texts to use in it.
    pub(super) fn settled(&mut self, sig: &Sig, recv: &str, args: &Vec<String>) -> Option<(String, String, Vec<String>)> {
        let how = match self.templates.get(&sig.rb) {
            Some(how) => *how,
            None => {
                let how = template_order(sig);
                self.templates.insert(sig.rb.clone(), how);
                how
            }
        };
        if how == Order::Plain {
            return None;
        }
        let mut texts = vec![recv.to_string()];
        texts.extend(args.iter().cloned());
        let used = |i: usize| sig.rb.contains(&format!("${}", i)) || sig.rb.contains(&format!("%{}", i));
        let loose: Vec<usize> = (0..texts.len()).filter(|i| !self.is_inert(&texts[*i]) || how == Order::Inside && *i > 0 && used(*i) && !is_digits(&texts[*i]) && !texts[*i].starts_with("tmp_")).collect();
        if loose.is_empty() || how == Order::Swapped && loose.len() == 1 {
            return None;
        }
        let mut before = String::new();
        for i in loose {
            if !used(i) {
                before.push_str(&format!("{}; ", texts[i]));
                texts[i] = "nil".to_string();
                continue;
            }
            let tmp = self.temp();
            before.push_str(&format!("{} = {}; ", tmp, texts[i]));
            texts[i] = tmp;
        }
        let recv = texts.remove(0);
        Some((before, recv, texts))
    }

    // Can this be written twice, or not at all? A variable, a field, a literal.
    pub(super) fn is_inert(&self, s: &str) -> bool {
        if self.is_steady(s) {
            return true;
        }
        if s.contains(&CALLS) {
            return false;
        }
        let quoted = s.starts_with('"') && s.ends_with('"') && !s[1..s.len() - 1].contains('"');
        quoted || s.split('.').skip(1).all(|part| {
            let name = part.split(|c: char| !in_name(c)).next().unwrap_or("");
            name == "v" || is_digits(name) || self.cx.structs.values().any(|d| d.fields.iter().any(|f| ident(&f.name) == name))
        })
    }

    // Can this text stand in two places, and mean the same?
    pub(super) fn is_steady(&self, text: &str) -> bool {
        let text = plain(text);
        is_word(text.trim_start_matches('@')) || is_digits(&text) || self.steady.contains(&text)
    }

    // An argument as C gets it: a reference is a pointer to it, and what is in a MaybeUninit comes without.
    fn for_c(&mut self, x: String, t: &Ty) -> String {
        match t {
            Ty::Ref(to) | Ty::RefMut(to) => format!("Rust::Ptr.of({}, {})", x, self.type_ref(to)),
            Ty::Con(n, inner) if n == "MaybeUninit" || n == "ManuallyDrop" => {
                let x = format!("Rust.reinterpret({}, {}, {})", x, self.type_ref(t), self.type_ref(&inner[0]));
                self.for_c(x, &inner[0])
            }
            _ => x,
        }
    }

    // `Rust.ffi("div", [:i32, :i32], :by_value).call(a, b)`, with what C has to know of the struct.
    fn by_value(&mut self, sig: &Sig) -> Sig {
        let mut parts = sig.rb.split(":by_value").map(|s| s.to_string());
        let mut rb = parts.next().unwrap();
        let kinds = &rb.clone()[rb.find('[').unwrap()..];
        let mut at = if kinds.contains(']') { sig.params.len() } else { kinds.matches(", ").count() };
        for part in parts {
            let t = if at < sig.params.len() { strip(&sig.params[at]) } else { strip(&sig.ret) };
            rb.push_str(&self.type_ref(&t));
            at = if part.contains(']') { sig.params.len() } else { at + part.matches(", ").count() };
            rb.push_str(&part);
        }
        Sig { rb, ..sig.clone() }
    }

    // For a Cow of something with an `impl ToOwned`, which makes something else of it: the name of that method.
    pub(super) fn own_to_owned(&mut self, cow: &Ty) -> Option<String> {
        let lent = strip(payload(cow).first().filter(|_| is_con(cow, "Cow"))?);
        if !self.cx.is_user(&con_name(&lent)) {
            return None;
        }
        let c = self.cx.callee(&lent, "to_owned", &Vec::new())?;
        Some(self.name_ref(&c))
    }

    pub(super) fn fill(&mut self, sig: &Sig, recv: &str, callee: &Callee, args: &Vec<String>, ret: &Ty) -> String {
        if sig.rb.starts_with("Rust.ffi(\"pthread_") || sig.rb.starts_with("Rust::CHeap.") || sig.rb.starts_with("Rust::ThreadEnd.") {
            self.wants_low = true; // a lock is where it is, and memory has to be somewhere
        }
        if sig.name == "raw_get" && sig.owner == "UnsafeCell" {
            self.wants_low = true; // any pointer may have been made one to a cell
        }
        if sig.rb.starts_with("Rust.ffi(") && !self.cx.low {
            // What C is to look at, or gives back, has to be in memory.
            self.wants_low = self.wants_low || sig.rb.contains("ptr") || sig.rb.contains(":by_value");
        } else if sig.rb.starts_with("Rust.ffi(") && sig.rb.contains(":by_value") {
            let sig = self.by_value(sig);
            return self.fill(&sig, recv, callee, args, ret);
        }
        if sig.owner == "mem" {
            if let Some(s) = self.staying(sig, callee, args.clone(), &mut |g, args| g.fill(sig, recv, callee, &args, ret)) {
                return s;
            }
        }
        let for_c: Vec<String>;
        let args = if self.cx.low && sig.rb.starts_with("Rust.ffi(") {
            for_c = args.iter().zip(&sig.params).map(|(x, t)| self.for_c(x.clone(), t)).collect();
            &for_c
        } else {
            args
        };
        if let Some(why) = sig.rb.strip_prefix('?') {
            die(self.line, &format!("cannot call `{}`: {} is not supported", sig.name, why));
        }
        if let (true, Some(from)) = (sig.rb == "Rust.to_int($1)", callee.args.last()) {
            // Between integers there is nothing to do.
            let from = self.cx.full(from);
            if scalar(&from) && is_int(&con_name(&from)) {
                return args[0].clone();
            }
        }
        if ["$0.merge!($1.to_a.to_h)", "$0.merge($1.to_set)"].contains(&sig.rb.as_str()) && recv.contains(".tidy") {
            // One at a time: what a list has twice is dropped once.
            let mut sig = sig.clone();
            sig.rb = if sig.owner == "HashMap" { "$0.merge!($1)" } else { "$0.merge($1)" }.to_string();
            return self.fill(&sig, recv, callee, args, ret);
        }
        if let Some((before, recv, args)) = self.settled(sig, recv, args) {
            return first_then(&before, self.fill(sig, &recv, callee, &args, ret));
        }
        if sig.rb.starts_with("$0.copy_from_slice(") && sig.name == "clone_from_slice" && !self.cx.is_copy(&payload(&strip(&self.cx.full(&callee.self_ty)))[0]) {
            let mut sig = sig.clone();
            sig.rb = sig.rb.replace("$0.copy_from_slice(", "$0.clone_from_slice("); // which says something else if they are not as long
            return self.fill(&sig, recv, callee, args, ret);
        }
        if let ("extend_from_within", Some((before, copied))) = (sig.name.as_str(), sig.rb.split_once(".deep_dup")) {
            let item = payload(&self.cx.full(&callee.self_ty))[0].clone();
            if clone_place(&self.cx.exact(&item)).is_some() {
                let mut sig = sig.clone();
                sig.name = "extend".to_string(); // (not once more)
                sig.rb = format!("{}.map{}", before, copied);
                let (call, each) = (self.fill(&sig, recv, callee, args, ret), self.dup_block_at(&item, "alloc/src/vec/mod.rs:3993:45"));
                let at = call.len() - copied.len();
                return format!("{}{}{}", &call[..at], each, &call[at..]);
            }
        }
        // What a copy of `&T`, or of something with one inside, must leave alone.
        let made = ret.clone();
        if sig.rb.contains(".deep_dup") {
            let own = self.cx.full(&callee.self_ty);
            let whole = if sig.name == "clone_from" { own } else if is_unit(&made) { strip(&own) } else { made.clone() };
            if let Some(parts) = self.dup_parts(&whole) {
                let mut sig = sig.clone();
                for k in ["$0.slice_at($1)", "$0", "$1"] {
                    let new = self.dup_text(k, &parts, "deep_dup");
                    sig.rb = sig.rb.replace(&format!("{}.deep_dup", k), &new);
                }
                return self.fill(&sig, recv, callee, args, ret);
            }
        }
        if (sig.rb.starts_with("Rust::Iter.repeat") || sig.rb.starts_with("Rust.times") && con_name(&made) == "Vec") && sig.name != "repeat_with" {
            let how = self.dup_block_at(&payload(&made)[0], match sig.name.as_str() {
                "repeat" => "core/src/iter/sources/repeat.rs:83:27",
                _ => "core/src/iter/sources/repeat_n.rs:125:37",
            });
            if !how.is_empty() {
                let mut sig = sig.clone();
                let cells = match sig.name.as_str() {
                    "repeat" => ".cells(\"core/src/iter/sources/repeat.rs:71:10\", true)",
                    "repeat_n" => ".cells(\"core/src/iter/sources/repeat_n.rs:63:10\", true)",
                    _ => "",
                };
                let itself = self.clones && clone_place(&self.cx.exact(&payload(&made)[0])) == Some("");
                sig.name = "repeat_with".to_string();
                return format!("{}{}{}", self.fill(&sig, recv, callee, args, ret), how, if itself { cells } else { "" });
            }
        }
        if sig.owner == "iter" && ["once", "successors"].contains(&sig.name.as_str()) && self.clones {
            let cells = self.cells(&payload(&made)[0], "core/src/option.rs:2280:31");
            if let Some(parts) = self.dup_parts(&payload(&made)[0]).or(Some("true".to_string()).filter(|_| !cells.is_empty())) {
                let mut sig = sig.clone();
                let more = sig.name == "successors";
                sig.name = "repeat_with".to_string();
                let s = self.fill(&sig, recv, callee, args, ret);
                // (The block of `successors` is still to come.)
                return if more { format!("{}, {}{})", s.strip_suffix(')').unwrap(), parts, cells.replace(".cells(", ", ").trim_end_matches(')')) } else { format!("{}.mine({}){}", s, parts, cells) };
            }
        }
        if sig.owner == "Cow" && (sig.name == "into_owned" || sig.name == "to_mut") {
            let holder = strip(&self.cx.full(&callee.self_ty));
            if let Some(own) = self.own_to_owned(&holder) {
                return format!("Rust::Cow.{}({}) {{ |x| x.{} }}", sig.name, strip_parens(recv), own);
            }
            let how = self.dup_block_at(&payload(&holder)[0], "alloc/src/borrow.rs:78:14");
            if !how.is_empty() {
                return format!("Rust::Cow.{}({}){}", sig.name, strip_parens(recv), how);
            }
        }
        if sig.name == "unwrap_or_clone" && !sig.user {
            return format!("{}.unwrap_or_clone{}", atom(&args[0]), self.dup_block(&payload(&self.cx.full(&callee.self_ty))[0]));
        }
        if let (true, Some(from)) = (sig.owner == "Cow" && sig.name == "from", callee.args.last()) {
            let from = self.cx.full(from);
            return match con_name(&from).as_str() {
                "Cow" => args[0].clone(),
                _ => format!("Rust::Cow::{}[{}]", if show(&from).starts_with('&') { "Borrowed" } else { "Owned" }, args[0]),
            };
        }
        if sig.owner == "Cell" && sig.name == "get" && self.dup_parts(&made).is_some() {
            return self.dup_with(&format!("{}.v", atom(recv)), &made, "deep_dup");
        }
        if sig.rb.starts_with('=') {
            let op = sig.rb[1..].to_string();
            if op == "!" {
                return self.negated(recv, &con_name(&callee.self_ty));
            }
            if op == "neg" {
                let n = con_name(&callee.self_ty);
                return if is_int(&n) { format!("(-{}).{}", atom(recv), self.fitted(&n)) } else { format!("(-{})", atom(recv)) };
            }
            if op.ends_with('=') {
                let place = format!("{}.v", atom(recv));
                if !self.is_steady(recv) {
                    let cur = free_name("cur", &args[0]);
                    let v = self.arith(&op[..op.len() - 1], &cur, &args[0], &strip(&callee.self_ty));
                    return format!("{}.update {{ |{}| {} }}", atom(recv), cur, v);
                }
                return format!("{} = {}", place, self.arith(&op[..op.len() - 1], &place, &args[0], &strip(&callee.self_ty)));
            }
            return format!("({})", self.arith(&op, recv, &args[0], &strip(&callee.self_ty)));
        }
        let picks = sig.owner == "Any" || sig.owner == "cmp" || sig.name == "select_unpredictable";
        if let ("max" | "min" | "clamp" | "max_by" | "min_by" | "max_by_key" | "min_by_key" | "select_unpredictable", true) = (sig.name.as_str(), picks) {
            // The type may have its own idea of this.
            let (t, x, rest) = if sig.owner == "Any" { (callee.self_ty.clone(), recv, &args[..]) } else { (callee.args[0].clone(), args[0].as_str(), &args[1..]) };
            if self.has_own_max(&t) {
                if let Some(c) = self.cx.callee(&t, &sig.name, &Vec::new()) {
                    return format!("{}.{}({})", atom(x), self.name_ref(&c), rest.join(", "));
                }
            }
            if self.needs_drop(&t) {
                // What was not picked is gone.
                self.tidies = true;
                let parts = self.drop_parts(&t).unwrap_or("true".to_string());
                if sig.name == "select_unpredictable" {
                    return format!("Rust.pick_guarded({}, {}, {}, {})", args[0], args[1], args[2], parts);
                }
                let keys = match callee.args.get(1) {
                    Some(k) if sig.name.ends_with("_by_key") && self.needs_drop(k) => format!(", {}", self.drop_parts(k).unwrap_or("true".to_string())),
                    _ => String::new(),
                };
                return if sig.name == "clamp" {
                    format!("Rust.clamp_tidily({}, {}, {})", x, rest.join(", "), parts)
                } else if sig.name.contains("_by") {
                    format!("Rust.pick_by(:{}, {}, {}, {}{})", sig.name, args[0], args[1], parts, keys)
                } else {
                    format!("Rust.pick({}, {}, {}) {{ |a, b| Rust.{}(a, b) }}", x, rest[0], parts, sig.name)
                };
            }
            if sig.name == "clamp" && (self.has_order(&t) || ["bool", "()"].contains(&con_name(&strip(&t)).as_str())) {
                return format!("Rust.clamp({}, {})", x, rest.join(", "));
            }
        }
        if !sig.user && (sig.name == "clone_from_slice" || sig.name == "fill" && sig.owner == "Vec") {
            let list = peel(unborrowed(&self.cx.exact(&callee.self_ty)));
            let of = if sig.name == "fill" { self.refreshing(&payload(&list)[0]).map(|_| ()) } else { Some(()) };
            if let Some(how) = of.and_then(|_| self.refreshing(&list)) {
                return format!("Rust.{}({}, {}, {})", if sig.name == "fill" { "refresh_all" } else { "refresh_slice" }, recv, args[0], how);
            }
        }
        if sig.name == "clone_from" && !sig.user && matches!(self.cx.exact(&callee.self_ty), Ty::Ref(_)) {
            return format!("{}.v = {}", atom(recv), args[0]); // `Clone::clone_from(&mut r, &s)`, of two references
        }
        if let ("clone_into", false, Some(how)) = (sig.name.as_str(), sig.user, args.first().and_then(|_| self.refreshing(unborrowed(&self.cx.exact(callee.args.last()?).clone())))) {
            let t = strip(callee.args.last().unwrap());
            return if self.kind(&t) == Kind::InPlace { format!("Rust.refresh({}, {}, {})", args[0], recv, how) } else { format!("Rust.refresh_in({}, {}, {})", args[0], recv, how) };
        }
        if sig.name == "clone_from" && !sig.user {
            let t = replaceable(strip(&callee.self_ty), || true);
            let whole = unborrowed(&self.cx.exact(&callee.self_ty)).clone();
            let found = if !is_mark(&whole, "Pin") && self.own_clone_from.contains(&con_name(&t)) { self.cx.callee(&t, "clone_from", &Vec::new()) } else { None };
            if let Some(c) = found {
                return if self.uses_me(&c) { format!("{}.v.{}({}, {})", atom(recv), self.name_ref(&c), recv, args[0]) } else { format!("{}.{}({})", atom(recv), self.name_ref(&c), args[0]) };
            }
            if let Some(how) = self.refreshing(&whole) {
                return if self.kind(&t) == Kind::InPlace { format!("Rust.refresh({}, {}, {})", recv, args[0], how) } else { format!("Rust.refresh_in({}, {}, {})", recv, args[0], how) };
            }
            let copy = self.dup_with(&args[0], if leads_to_held(&peel(&whole)) { &whole } else { &t }, "deep_dup");
            if self.needs_drop(&t) {
                return format!("Rust.{}({}, {})", if self.kind(&t) == Kind::InPlace { "overwrite" } else { "reset" }, recv, copy);
            }
            return if self.kind(&t) == Kind::InPlace { format!("{}.replace({})", atom(recv), copy) } else { format!("{}.v = {}", atom(recv), copy) };
        }
        let recv_ty = &con_name(&callee.self_ty);
        if sig.owner == "str" && ["from_utf8", "from_utf8_unchecked"].contains(&sig.name.as_str()) && !sig.user && self.found.is_known("str") {
            return sig.rb.replace("from_utf8($1)", &format!("text_in({})", strip_parens(&args[0])));
        }
        if (sig.owner == "str" && sig.name == "as_bytes" || sig.owner == "String" && sig.name == "from_utf8_lossy") && !sig.user && self.found.is_known("str") {
            return if sig.name == "as_bytes" { format!("Rust.bytes_of({})", strip_parens(recv)) } else { format!("Rust.lossy_in({})", strip_parens(&args[0])) };
        }
        if self.cx.low && !sig.user && ["as_ptr", "as_ptr_range", "substr_range", "subslice_range", "element_offset"].contains(&sig.name.as_str()) {
            if sig.owner == "str" {
                self.found.want("str".to_string());
            } else if sig.owner == "Vec" {
                self.found.want("[]".to_string());
                if payload(&callee.self_ty).first().is_some_and(|t| con_name(t) == "u8") {
                    self.found.want("str".to_string()); // these may be the bytes of some text
                }
            }
        }
        self.note_types(ret);
        // f32 borrows f64's methods and rounds the answer.
        let single = sig.owner == "Float" && recv_ty == "f32";
        let bits = sig.owner == "Any" && is_int(recv_ty) && is_signed(recv_ty) && ["fmt_LowerHex", "fmt_UpperHex", "fmt_Binary", "fmt_Octal"].contains(&sig.name.as_str());
        let recv = if bits { radix_view(recv, recv_ty, "x") } else if single { format!("{}.to_f", atom(recv)) } else { recv.to_string() };
        let args: Vec<String> = args.iter().map(|a| if single { format!("{}.to_f", atom(a)) } else { a.clone() }).collect();
        if let Some(code) = pack_code(recv_ty).filter(|_| sig.owner == "Int" && sig.name.ends_with("e_bytes")) {
            let end = if sig.name.ends_with("_be_bytes") { '>' } else { '<' };
            return if sig.name.starts_with("to_") {
                format!("[{}].pack(\"{}{}\").bytes", strip_parens(&recv), code, end)
            } else {
                format!("{}.pack(\"C*\").unpack1(\"{}{}\")", atom(&args[0]), code, end)
            };
        }
        let mut out = String::new();
        let site = if sig.user { String::new() } else { self.sites.plant() };
        let t: Vec<char> = if args.len() == 1 { with_literal(sig, &args[0]) } else { sig.rb.clone() }.chars().collect();
        let mut i = 0;
        while i < t.len() {
            let c = t[i];
            let next = if i + 1 < t.len() { t[i + 1] } else { ' ' };
            if (c == '$' || c == '%') && next.is_ascii_digit() {
                let k = next.to_digit(10).unwrap() as usize;
                if k > args.len() {
                    die(self.line, &format!("`{}` is missing an argument", sig.name));
                }
                if k == 0 {
                    // A template that is nothing but the receiver passes it through untouched.
                    out.push_str(&if t.len() == 2 { recv.clone() } else { atom(&recv) });
                } else if c == '%' || (i == 0 && t.len() > 2) || !stands_alone(&t, i) {
                    out.push_str(&atom(&args[k - 1]));
                } else {
                    out.push_str(&args[k - 1]);
                }
                i += 2;
            } else if c == '$' && next == 'S' {
                out.push_str(recv_ty);
                i += 2;
            } else if c == '$' && next == 'D' {
                // `get_or_insert_default` lends what it made; else a `&Styles` or `*mut T` has a default of its own.
                let t = if matches!(sig.ret, Ty::RefMut(_)) { strip(ret) } else { ret.clone() };
                out.push_str(&self.default_of(&t));
                i += 2;
            } else if c == '$' && next == 'M' {
                // `_ref` when the caller needs a cell for what comes back.
                if self.wants_cell(ret) {
                    out.push_str("_ref");
                }
                i += 2;
            } else if c == '$' && next == 'H' {
                let (builder, cap) = (args[args.len() - 1].clone(), if args.len() > 1 { Some(args[0].clone()) } else { None });
                let plain = if con_name(ret) == "HashMap" { "{}" } else { "Set[]" };
                let plain = match &cap {
                    Some(n) if self.asks_capacity || !self.modest => format!("Rust.with_capacity({}, {}, {})", plain, n, self.item_size(&sig.owner, ret)),
                    _ => plain.to_string(),
                };
                let idle = self.is_inert(&builder) || builder.contains("RandomState");
                let plain = if idle { plain } else { format!("({}; {})", builder, plain) };
                out.push_str(&self.table(ret, Some(builder), cap).unwrap_or(plain));
                i += 2;
            } else if c == '$' && next == 'B' {
                let own = self.filling.as_ref().unwrap().self_ty.clone();
                out.push_str(&self.item_size(&sig.owner, &own).to_string());
                i += 2;
            } else if c == '$' && next == 'J' {
                // Of `Ref::map` and its kind: are they places, what the closure gets and what it gives?
                let cells: Vec<String> = callee.args.iter().filter(|t| !matches!(t, Ty::Fn(_, _))).map(|t| {
                    let t = self.cx.exact(t);
                    let cell = if sig.owner == "RefMut" { self.kind(&t) == Kind::Value } else { self.is_placed(&t) };
                    cell.to_string()
                }).collect();
                if cells.contains(&"true".to_string()) {
                    out.push_str(&format!(", {}", cells.join(", ")));
                }
                i += 2;
            } else if c == '$' && next == 'E' {
                let item = payload(&self.filling.as_ref().unwrap().self_ty).first().cloned();
                if item.map(|t| self.kind(&t) != Kind::InPlace).unwrap_or(false) {
                    out.push_str("_ref");
                }
                i += 2;
            } else if c == '$' && next == 'P' {
                let item = payload(&self.filling.as_ref().unwrap().self_ty).first().cloned();
                if item.is_some_and(|t| self.is_placed(&t)) {
                    out.push_str("_placed");
                }
                i += 2;
            } else if c == '$' && next == 'N' {
                let c = self.filling.as_ref().unwrap();
                let at = self.cx.sigs[c.sig].generics.iter().position(|g| g == "N").unwrap();
                out.push_str(&con_name(&c.args[at])[1..]);
                i += 2;
            } else if c == '$' && next == 'O' {
                out.push_str(if self.unchecked { "false" } else { "true" });
                i += 2;
            } else if c == '$' && next == 'G' {
                out.push_str(&self.cx.has_drop_glue(&callee.args[0], 0).to_string());
                i += 2;
            } else if c == '$' && next == 'V' {
                // From a pointer to a reference, which is a cell only if it has to be.
                out.push_str(if self.wants_cell(ret) { ".cell" } else if find_mut(ret).is_some() { ".live" } else { ".v" });
                i += 2;
            } else if c == '$' && next == 'L' {
                let own = callee.args.first().cloned().unwrap_or(unit());
                let t = match t[i + 2] {
                    'r' => self.cx.exact(&payload(ret)[0]),
                    'p' => payload(&payload(ret)[0])[0].clone(),
                    'B' => self.cx.exact(&con1("Box", own)),
                    'W' => self.cx.exact(&con1("Box", callee.args[1].clone())),
                    'U' => con1("MaybeUninit", own),
                    'V' => slice_of(own),
                    k => callee.args.get(k.to_digit(10).unwrap() as usize).cloned().unwrap_or_else(|| die(self.line, &format!("the type `{}` works on is not known here", sig.name))),
                };
                out.push_str(&self.type_ref(&t));
                i += 3;
            } else if c == '$' && next == 'K' {
                out.push_str(match con_name(ret).as_str() {
                    "Option" => "Some",
                    "ControlFlow" => "Rust::ControlFlow::Continue",
                    _ => "Ok",
                });
                i += 2;
            } else if c == '$' && next == 'C' {
                // Capacity is only worth remembering in programs that ask about it.
                let body = split_capacity(&sig.rb).0;
                if self.asks_capacity || !self.modest {
                    let size = self.item_size(&sig.owner, ret);
                    out.push_str(&format!("Rust.with_capacity({}, {}, {})", body, args[0], size));
                } else {
                    out.push_str(&body);
                }
                i = t.len();
            } else if c == '$' && next == 'R' {
                out.push_str(&con_name(payload(ret).first().unwrap_or(ret)));
                i += 2;
            } else {
                if call_at(&t, i) || (c == 'r' && sig.rb[..].starts_with("raise(") && i == 0) {
                    out.push_str(&site);
                }
                out.push(c);
                i += 1;
            }
        }
        if self.unchecked && ["pow", "abs", "next_power_of_two", "next_multiple_of"].contains(&sig.name.as_str()) && out.ends_with(&format!(".{}", recv_ty)) {
            out = format!("{}.as_{}", out.trim_end_matches(&format!(".{}", recv_ty)), recv_ty);
        }
        if let Some(whole) = out.strip_suffix(&format!(".as_{}", recv_ty)).filter(|_| sig.rb.ends_with(".as_$S")) {
            out = cut_to(whole, &recv_ty);
        }
        if single && con_name(ret) == "f32" { format!("{}.f32", atom(&out)) } else { out }
    }

    // Is there a reference in here that has to be a cell?
    pub fn wants_cell(&self, t: &Ty) -> bool {
        match t {
            Ty::Ref(x) => self.is_placed(x),
            Ty::RefMut(x) => self.kind(x) != Kind::InPlace,
            Ty::Con(_, args) => args.iter().any(|a| self.wants_cell(a)),
            Ty::Fn(args, r) => args.iter().any(|a| self.wants_cell(a)) || self.wants_cell(r),
            _ => false,
        }
    }

    // What the references in `&&T` lead to, innermost first, as far as those are cells. If there are any, a value of that type is one
    // to Ruby, whatever T is, and so are `&mut &T`'s insides and a `Box<&T>`.
    pub fn cell_types(&self, t: &Ty) -> Vec<Ty> {
        match t {
            Ty::Ref(x) => {
                let mut out = self.cell_types(x);
                if self.is_placed(x) {
                    out.push((**x).clone());
                }
                out
            }
            Ty::Tag(_, x) => self.cell_types(x),
            Ty::Con(n, args) if n != HELD && !matches!(mark_of(n, args), Mark::None | Mark::Shared) => self.cell_types(&args[0]),
            _ => Vec::new(),
        }
    }

    // `impl Sink for &mut S`, with a number or another `&mut` for S: what is in the cell of self is a cell too.
    pub(super) fn nested_cells(&self, c: &Callee) -> bool {
        match behind_refs(&self.cx.exact(&c.self_ty)) {
            Ty::RefMut(x) => self.kind(&self.cx.lent(x)) != Kind::InPlace,
            _ => false,
        }
    }

    // `fn then<P: Parser>(self, next: P)` with a body: no trait object has that, but what `fn f() -> impl Parser`
    // returns has. It is compiled for that type, and lives in the trait's module. So is `fn wrap(self) -> impl Step`,
    // which for each type would bring another, and `fn by_ref(&mut self) -> &mut Self where Self: Sized`.
    pub fn is_generic_default(&self, sig: usize) -> bool {
        let s = &self.cx.sigs[sig];
        let generic = s.generics.len() > s.n_impl;
        if !s.in_trait || !s.has_body || !s.user || !generic && s.self_kind != SelfKind::Value && !self.cx.defs[sig].needs_sized {
            return false;
        }
        let replaced = self.trait_sigs.get(&s.trait_name).is_some_and(|l| l.iter().any(|i| self.cx.sigs[*i].name == s.name));
        if replaced && generic {
            die(self.line, &format!("`{}` of an `impl {}` is not supported if some impl has its own", s.name, s.trait_name));
        }
        !replaced
    }

    // Applies an already rendered receiver and arguments to a signature.
    pub(super) fn call_sig(&mut self, c: &Callee, recv: &str, args: &Vec<String>, ret: &Ty) -> String {
        self.filling = Some(c.clone());
        let sig = self.cx.sigs[c.sig].clone();
        if sig.name == "type_id" && sig.owner == "Any" {
            let t = strip_ref(&self.cx.exact(&c.self_ty));
            return if is_dyn(&t) && unboxed(&t).is_none() { format!("{}.type_id", atom(recv)) } else { self.type_id(&t) };
        }
        if let Some(tr) = sig.name.strip_prefix("fmt_").filter(|tr| sig.owner == "Any" && FORMATS.contains(tr)) {
            self.formats_as(tr, &c.self_ty);
        }
        if sig.rb.starts_with('?') {
            die(self.line, &format!("cannot call `{}`: {} is not supported", sig.name, &sig.rb[1..]));
        }
        if !sig.rb.is_empty() {
            return self.fill(&sig, recv, c, args, ret);
        }
        let name = if !sig.user {
            sig.name.clone()
        } else if is_dyn(&c.self_ty) && sig.in_trait && !self.is_generic_default(c.sig) && !self.cx.beside_table(c) {
            self.slot_of(&sig.trait_name, &c.args, &self.cx.rnames[c.sig].clone())
        } else {
            self.name_ref(c)
        };
        if args.is_empty() {
            return format!("{}.{}", atom(recv), name);
        }
        format!("{}.{}({})", atom(recv), name, args.join(", "))
    }

    // Of these, `impl Sum<Mine> for u64` makes a number: std has nothing for them.
    pub(super) fn is_own_item(&self, item: &Ty) -> bool {
        let item = strip(item);
        self.cx.is_user(&con_name(&unboxed(&item).unwrap_or(item)))
    }

    // `it.sum()`, where `out` says what to make of the items.
    pub(super) fn summed(&mut self, r: &str, name: &str, from: &Ty, out: &Ty) -> String {
        let n = con_name(out);
        if n == "Option" || n == "Result" {
            // Stops at the first None or Err.
            let inner = payload(out)[0].clone();
            let ok = if n == "Option" { "Some" } else { "Ok" };
            let item = payload(&strip(from)).first().map(|t| payload(t)).and_then(|p| p.first().cloned());
            let own = if self.cx.is_user(&con_name(&inner)) || item.as_ref().is_some_and(|i| self.is_own_item(i)) { item.and_then(|i| self.cx.callee(&inner, name, &vec![con1("Iter", i)])) } else { None };
            if let Some(c) = own {
                let class = self.class_ref(&inner);
                return format!("{}.try_collect({}, ->(all) {{ {}.{}(all) }})", atom(r), ok, class, self.name_ref(&c));
            }
            return format!("{}.try_collect({}, [:{}, :{}])", atom(r), ok, name, con_name(&inner));
        }
        let item = payload(&strip(from));
        if self.cx.is_user(&n) || item.first().is_some_and(|i| self.is_own_item(i)) {
            if let Some(c) = self.cx.callee(out, name, &vec![con1("Iter", item[0].clone())]) {
                let class = self.class_ref(out);
                return format!("{}.{}({})", class, self.name_ref(&c), r);
            }
            let line = self.line;
            die(line, &format!("no `{}` of `{}` for `{}`", name, show(from), show(out)));
        }
        if is_int(&n) && self.unchecked {
            return format!("{}.{}.as_{}", atom(r), name, n);
        }
        let how = if is_int(&n) { format!("(:{})", n) } else if is_float(&n) { if n == "f64" { "(:f64)".to_string() } else { "(:f32)".to_string() } } else { String::new() };
        format!("{}.{}{}", atom(r), name, how)
    }

    // `Trait::method(recv, args)`, where finish_method would have seen `recv.method(args)`.
    pub(super) fn call_path(&mut self, c: &Callee, recv: &str, from: &Ty, args: &Vec<String>, ret: &Ty, line: usize) -> String {
        let (user, name) = (self.cx.sigs[c.sig].user, self.cx.sigs[c.sig].name.clone());
        if !user {
            match name.as_str() {
                "into" => return self.convert(recv, from, ret, line),
                "collect" => if let Some(c) = self.from_iter(ret, from) {
                    return format!("{}.{}({})", self.class_ref(ret), self.name_ref(&c), recv);
                } else { return format!("{}.{}", atom(recv), self.collector(ret, &payload(from)[0], line)) },
                "sum" | "product" => return self.summed(recv, &name, from, ret),
                "parse" => return format!("{}.parse(:{})", atom(recv), con_name(&payload(ret)[0])),
                "hash" => {
                    let ht = hasher(&self.cx.full(&mut_to(c.args[c.args.len() - 1].clone())));
                    return self.hash_once(recv, from, &args[0], &ht);
                }
                "downcast_ref" | "downcast" => {
                    let t = match payload(ret)[0].clone() {
                        Ty::Ref(x) if name == "downcast_ref" => *x,
                        Ty::Con(n, of) if name == "downcast" && (n == "Box" || (n == "Rc" || n == "Arc") && is_con(&strip(from), "Rc")) => of[0].clone(),
                        t if is_held(&t) => {
                            let t = unmark(&t).unwrap();
                            return format!("{}.downcast_held(\"{}\")", atom(recv), show(&identity(&t)));
                        }
                        t => t,
                    };
                    return format!("{}.{}(\"{}\")", atom(recv), name, self.known_by(&t));
                }
                "try_into" | "unzip" | "downcast_mut" | "is" | "or_default" | "concat" | "join" => {
                    die(line, &format!("`{}` through a path is not supported; write it as a method call, inside a closure if need be", name))
                }
                _ => {}
            }
        }
        self.call_sig(c, recv, args, ret)
    }

    pub(super) fn static_call(&mut self, c: &Callee, args: &Vec<String>, ret: &Ty, line: usize) -> String {
        self.filling = Some(c.clone());
        let sig = self.cx.sigs[c.sig].clone();
        if !sig.user {
            if sig.name == "from_str" && self.cx.in_rust(&con_name(&c.self_ty)) {
                // `.map(FromStr::from_str)`: whose it is only came out later.
                if let Some(own) = self.cx.callee(&c.self_ty, "from_str", &Vec::new()).filter(|own| self.cx.sigs[own.sig].user) {
                    return self.static_call(&own, args, ret, line);
                }
            }
            if sig.name.ends_with("_in") && ["Box", "Vec"].contains(&sig.owner.as_str()) && !["System", "Global"].contains(&con_name(&c.args[c.args.len() - 1]).as_str()) {
                die(line, "Ruby allocates everything its own way, so an allocator of your own would never be asked");
            }
            if sig.owner == "Vec" && sig.name == "with_capacity" && payload(&self.cx.full(ret)).first() == Some(&unit()) && (!is_digits(&args[0]) || args[0].len() > 7) {
                return format!("Rust.room_for_units({})", args[0]);
            }
            if sig.owner == "String" && sig.name == "from" && args[0].starts_with('"') {
                return format!("+{}", args[0]);
            }
            if sig.owner == "any" {
                if is_vague(&c.args[0], &self.cx.homes) {
                    finer(NAMED);
                }
                let t = with_paths(&c.args[0], &self.cx);
                if let Some(what) = unclear(&t, true).or(unknown(&t, &self.cx.homes)) {
                    if ["a closure", "a function"].contains(&what.as_str()) {
                        // Generic code has this for every type, and may never ask.
                        return format!("Rust.unknowable(\"Flame Fusion does not know what rustc calls {}\")", what);
                    }
                    die(line, &format!("Flame Fusion does not know what rustc calls {}", what));
                }
                return format!("{:?}", full_name(&t, &self.cx.homes));
            }
            if sig.owner == "Int" && sig.name.ends_with("_value") {
                return int_const(&con_name(&c.self_ty), if sig.name == "max_value" { "MAX" } else { "MIN" });
            }
            if sig.name == "try_from" && c.args.len() == 1 {
                return self.try_convert(&args[0], &c.args[0], ret, line);
            }
            if self.cx.low && sig.owner == "Vec" && sig.name == "from" && matches!(c.args.last(), Some(Ty::Con(n, _)) if n == "VecDeque") {
                return format!("Rust.undeque({})", args[0]);
            }
            if sig.owner == "TypeId" {
                return self.type_id(&c.args[0]);
            }
            if sig.name == "hash_slice" {
                let ht = hasher(&self.cx.full(&mut_to(c.args[c.args.len() - 1].clone())));
                // `u8::hash_slice` says what it is a slice of, `Hash::hash_slice` does not.
                let own = strip(&self.cx.full(&c.self_ty));
                let item = if con_name(&own) == "Hash" { c.args[c.args.len() - 2].clone() } else { own };
                // (All but the length, which comes first.)
                let list = if self.is_steady(&args[0]) { args[0].clone() } else { self.temp() };
                let all = self.hash_into(&list, &con1("Vec", item), &args[1], &ht);
                let items = &all[all.find("; ").unwrap() + 2..];
                return if list == args[0] { items.to_string() } else { format!("({} = {}; {})", list, args[0], items) };
            }
            if sig.rb.is_empty() {
                let cell = find_mut(ret).map(|t| self.kind(&t) != Kind::InPlace).unwrap_or(false);
                let how = if sig.name == "make_mut" { 
                    let t = payload(&self.cx.full(&c.self_ty))[0].clone();
                    if is_slice(&t) && clone_place(&self.cx.exact(&t)).is_some() {
                        let copy = self.dup_with("x", &t, "deep_dup");
                        format!(" {{ |x| {} }}", self.clone_site(copy, &payload(&t)[0], "core/src/clone/uninit.rs:45:43"))
                    } else { self.dup_block_at(&t, "core/src/clone/uninit.rs:20:33") }
                } else { String::new() };
                return format!("Rust::{}.{}{}({}){}", sig.owner, sig.name, if cell { "_ref" } else { "" }, args.join(", "), how);
            }
            if sig.owner == "array" && sig.name == "from_fn" {
                let count = con_name(&payload(ret)[1]);
                return format!("Array.new({}, {})", &count[1..], args[0]).replace(", &->", ", &->");
            }
            if sig.name == "from" && !sig.user {
                if let Some(all) = self.gather(&args[0], &c.self_ty) {
                    return all;
                }
            }
            if sig.owner == "ManuallyDrop" && sig.name == "new" && con_name(&c.args[0]) == "Iter" {
                return format!("Rust::ManuallyDrop[Rust.leak({})]", args[0]);
            }
            if sig.owner == "Option" && sig.name == "from" {
                let given = c.args[c.args.len() - 1].clone();
                if con_name(&given) == "Option" && (is_borrow(&given) || show(&peel(&given)) == show(&peel(ret))) {
                    let suffix = match find_mut(ret) {
                        Some(t) if self.kind(&t) == Kind::Value => ".as_mut_ref",
                        Some(_) => ".v",
                        None => "",
                    };
                    return format!("{}{}", atom(&args[0]), suffix);
                }
            }
            if sig.name == "from_iter" && sig.owner == "String" && self.asks_capacity {
                return format!("{}.{}", atom(&args[0]), self.text_of(&c.args[0].clone()));
            }
            if sig.rb == "$1.$U" {
                // What collect() does.
                let items = payload(ret);
                let item = if sig.generics.last().is_some_and(|g| g == "U") { self.cx.full(&c.args[c.args.len() - 1]) } else if sig.owner.ends_with("Map") { tuple(items.into_iter().take(2).collect()) } else { items[0].clone() };
                // `map(HashSet::from_iter)` passes what may not be an iterator yet.
                let from = if is_word(&args[0]) { format!("Rust.iter({})", args[0]) } else { atom(&args[0]) };
                let anew = std::mem::take(&mut self.anew);
                return format!("{}{}.{}", from, anew, self.collector(&strip(ret), &item, line));
            }
            if sig.owner == "mem" && sig.name == "drop" && (matches!(c.args[0], Ty::Ref(_) | Ty::RefMut(_)) || self.cx.is_copy(&c.args[0])) {
                return format!("({}; nil)", args[0]);
            }
            if sig.owner == "mem" && sig.name == "drop" && self.any_drop {
                return self.drop_value(&args[0], &c.args[0]);
            }
            if sig.owner == "Layout" && sig.name == "for_value" && self.cx.is_unsized(&c.args[0]) {
                let name = if is_word(&args[0]) { args[0].clone() } else { self.temp() };
                let (size, align) = self.measure_value(&name, &c.args[0].clone(), line);
                let layout = format!("Rust::Layout.new({}, {})", size, align);
                return if name == args[0] { layout } else { format!("({} = {}; {})", name, args[0], layout) };
            }
            if sig.owner == "mem" && ["$Z", "$A", "$O", "$T"].contains(&sig.rb.as_str()) {
                let wide = c.args[0].clone();
                if sig.name.ends_with("_of_val") && self.cx.is_unsized(&wide) {
                    let (size, align) = self.measure_value(&args[0], &wide, line);
                    return if sig.name == "size_of_val" { size } else { align };
                }
                if sig.rb == "$O" {
                    return self.offset_of(&c.args[0], args[0].trim_matches('"'), line).to_string();
                }
                if sig.rb != "$T" {
                    let (size, align) = self.layout(&c.args[0], line);
                    return if sig.rb == "$Z" { size } else { align }.to_string();
                }
                return self.transmute(&args[0], &c.args[0], &c.args[1]);
            }
            return self.fill(&sig, "", c, args, ret);
        }
        if !sig.rb.is_empty() {
            return self.fill(&sig, "", c, args, ret);
        }
        if sig.in_trait && !sig.has_body {
            die(line, &format!("cannot tell which `{}` this means, for `{}`", sig.name, show(&c.self_ty)));
        }
        if sig.owner.is_empty() {
            return format!("{}({})", self.name_ref(c), args.join(", "));
        }
        let list = if args.is_empty() { String::new() } else { format!("({})", args.join(", ")) };
        let whole = unborrowed(unpinned(&c.self_ty));
        let class = self.class_ref(&if is_held(whole) { whole.clone() } else { strip(&c.self_ty) });
        format!("{}.{}{}", class, self.name_ref(c), list)
    }

    // The size and the alignment of a str, slice or trait object.
    pub(super) fn measure_value(&mut self, x: &str, t: &Ty, line: usize) -> (String, String) {
        if is_mark(t, "std::Path") {
            return (format!("{}.s.bytesize", atom(x)), "1".to_string());
        }
        if is_mark(t, "std::CStr") {
            return (format!("{}.all.size", atom(x)), "1".to_string());
        }
        if is_mark(t, "str") || is_mark(t, "std::OsStr") {
            return (format!("{}.bytesize", atom(x)), "1".to_string());
        }
        if is_slice(t) {
            let (each, align) = self.layout(&payload(t)[0], line);
            return (format!("{}.size * {}", atom(x), each), align.to_string());
        }
        self.found.want("dyn".to_string());
        let ptr = format!("Rust::Ptr.of({}, {})", x, self.type_ref(t));
        (format!("{}.size_behind", ptr), format!("{}.align_behind", ptr))
    }

    // A C function with `...`, called with more than it has names for: `Rust.ffi("open", [:ptr, :i32, :i32], :i32, 2)`,
    // where two are its own.
    fn with_more(&mut self, sig: &Sig, args: &Vec<Expr>, vals: &Vec<String>, line: usize) -> String {
        let n = sig.params.len();
        let more: Vec<String> = args[n..].iter().map(|a| {
            let t = self.exact_ty(a);
            match c_kind(&t) {
                _ if is_borrow(&t) => ":ptr".to_string(),
                Some(k) => format!(":{}", k),
                None => die(line, &format!("cannot pass a `{}` for the `...` of a C function", show(&t))),
            }
        }).collect();
        let (Some(end), Some(call)) = (sig.rb.find("], :"), sig.rb.find(").call(")) else { die(line, &format!("too many arguments for `{}`", sig.name)) };
        let own = &sig.rb[..end];
        let slots: Vec<String> = vals.iter().enumerate().map(|(i, v)| {
            let t = if i < n { sig.params[i].clone() } else { self.exact_ty(&args[i]) };
            if self.cx.low { self.for_c(v.clone(), &t) } else { v.clone() }
        }).collect();
        let tail = if sig.rb.ends_with(".cast($Lr)") { format!(".cast({})", self.type_ref(&strip(&sig.ret))) } else { String::new() };
        format!("{}{}{}{}, {}).call({}){}", own, if own.ends_with('[') { "" } else { ", " }, more.join(", "), &sig.rb[end..call], n, slots.join(", "), tail)
    }

    // How many bytes one item of this collection takes.
    pub(super) fn item_size(&mut self, owner: &str, t: &Ty) -> usize {
        let items = payload(t);
        match owner {
            "HashMap" => self.bytes_of(&tuple(items.iter().take(2).cloned().collect())).0,
            "Vec" | "VecDeque" | "BinaryHeap" | "HashSet" => self.bytes_of(&items[0]).0,
            _ => 1,
        }
    }

    // A number of items that needs no second look: it has no side effects, and memory would run out
    // long before it got too big.
    pub(super) fn is_modest(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Int(n, _) => n.len() < 10,
            ExprKind::Path(_) => !self.huge,
            ExprKind::Field(b, _) => !self.huge && self.repeatable(b),
            ExprKind::Method(b, name, _, args) => name == "len" && args.is_empty() && self.repeatable(b) && !self.is_own_method(e),
            ExprKind::Binary(op, a, b) => match op.as_str() {
                "+" | "*" => self.is_modest(a) && self.is_modest(b),
                "/" | "%" => self.is_modest(a) && matches!(&b.kind, ExprKind::Int(n, _) if n != "0"),
                _ => false,
            },
            ExprKind::Cast(a, _) => self.is_modest(a) && !is_signed(&con_name(&self.own_ty(a))) && !is_float(&con_name(&self.own_ty(a))),
            _ => false,
        }
    }

    // Size and alignment, for capacities: how far a Vec grows depends on them.
    // Can a list of the one be taken for a list of the other?
    fn sizes_agree(&self, a: &Ty, b: &Ty) -> bool {
        let holds = |a: &Ty, b: &Ty| is_con(a, "MaybeUninit") && show(&payload(a)[0]) == show(b);
        match (self.cx.layout_of(a), self.cx.layout_of(b)) {
            (Ok(x), Ok(y)) => x.size == y.size,
            _ => holds(a, b) || holds(b, a),
        }
    }

    pub(super) fn bytes_of(&mut self, t: &Ty) -> (usize, usize) {
        match self.cx.layout_of(t) {
            Ok(l) => (l.size, l.align),
            Err(_) => (8, 8),
        }
    }

    pub(super) fn layout(&mut self, t: &Ty, line: usize) -> (usize, usize) {
        let layout = self.cx.layout_of(t);
        if let (Some(what), false) = (self.cx.made_up(t), self.in_crate) {
            die(line, &format!("the size of {} depends on internals of rustc that Flame Fusion does not model", what));
        }
        match layout {
            Ok(l) => (l.size, l.align),
            Err(what) => die(line, &format!("the size of `{}` depends on internals of rustc that Flame Fusion does not model", what)),
        }
    }

    // A struct of the program's with nothing in it.
    pub fn holds_nothing(&self, t: &Ty) -> bool {
        matches!(t, Ty::Con(n, _) if self.cx.structs.contains_key(n))
            && self.cx.exact_fields(t).iter().all(|f| is_con(f, "()") || is_con(f, "PhantomData") || self.holds_nothing(f))
    }

    // `offset_of!(T, a.b)`
    pub(super) fn offset_of(&mut self, t: &Ty, path: &str, line: usize) -> usize {
        let mut t = t.clone();
        let mut at = 0;
        for field in path.split('.') {
            if !self.cx.is_open(&t) {
                self.layout(&t, line);
            }
            let name = if is_digits(field) { format!("_{}", field) } else { named_field(field.to_string()) };
            match self.cx.field_place(&t, &name) {
                Some((offset, inner)) => {
                    at += offset;
                    t = inner;
                }
                None => die(line, &format!("cannot tell where `{}` is in `{}`", field, show(&t))),
            }
        }
        at
    }

    pub(super) fn seen_as(&mut self, x: &str, from: &Ty, to: &Ty) -> String {
        if show(from) == show(to) { x.to_string() } else { self.transmute(x, from, to) }
    }

    pub(super) fn transmute(&mut self, x: &str, from: &Ty, to: &Ty) -> String {
        if let (Ty::Ref(a) | Ty::RefMut(a), Ty::Ref(b) | Ty::RefMut(b)) = (from, to) {
            // `&[u8]` as the `&Name` of a `struct Name([u8])`, or back.
            if self.wraps(a, b).or(self.wraps(b, a)).is_some() {
                let ty = self.type_ref(a);
                return format!("{}.v", self.retype(format!("Rust::Ptr.of({}, {})", x, ty), a, b));
            }
        }
        if let (Ty::Fn(a, r), Ty::Fn(b, s)) = (peel(from), peel(to)) {
            // A function called as one of another type: what goes in and what comes out are seen as that.
            if a.len() == b.len() && a.iter().chain([&*r]).zip(b.iter().chain([&*s])).any(|(p, q)| show(p) != show(q)) {
                let names: Vec<String> = (0..a.len()).map(|i| format!("a{}", i)).collect();
                let given: Vec<String> = names.iter().enumerate().map(|(i, n)| self.seen_as(n, &b[i], &a[i])).collect();
                let made = self.seen_as(&format!("f.({})", given.join(", ")), &r, &s);
                let made = format!("->({}) {{ {} }}", names.join(", "), made);
                return format!("{}.then {{ |f| {} }}", atom(x), if self.cx.low { format!("Rust::Mem.same_code(f, {})", made) } else { made });
            }
        }
        // The same for one that may be null.
        if let (Ty::Con(n, a), Ty::Con(m, b)) = (from, to) {
            if n == "Option" && m == "Option" && matches!((peel(&a[0]), peel(&b[0])), (Ty::Fn(_, _), Ty::Fn(_, _))) {
                let made = self.transmute("g", &a[0], &b[0]);
                return if made.starts_with("g.then") { format!("{}.map {{ |g| {} }}", atom(x), made) } else { x.to_string() };
            }
        }
        // `Vec<MaybeUninit<T>>` as `Vec<T>`, or a reference to one.
        let (a, b) = (strip(from), strip(to));
        let lists = |t: &Ty| is_con(t, "Vec") && !is_slice(t);
        if lists(&a) && lists(&b) && !is_own(from) && !is_own(to) && matches!(from, Ty::Con(_, _)) == matches!(to, Ty::Con(_, _)) {
            let (a, b) = (payload(&a)[0].clone(), payload(&b)[0].clone());
            if show(&a) != show(&b) && self.sizes_agree(&a, &b) {
                let how = if matches!(from, Ty::Con(_, _)) { "Rust.list_into" } else { "Rust::ListAs.over" };
                return format!("{}({}, {}, {})", how, x, self.type_ref(&a), self.type_ref(&b));
            }
        }
        let mut parts = Vec::new();
        for t in [from, to] {
            let many = !is_borrow(t) && !is_held(t) && !crate::memory::is_box(t) && con_name(t) == "Array";
            let item = if many { payload(t)[0].clone() } else { t.clone() };
            if is_borrow(&item) || is_held(&item) || crate::memory::is_box(&item) {
                continue; // `transmute(&n)` is about where n is
            }
            let n = con_name(&item);
            if (is_int(&n) && int_bits(&n) < 128) || ["f32", "f64"].contains(&n.as_str()) {
                parts.push(format!(":{}, {}", n, many));
            }
        }
        if parts.len() == 2 {
            return format!("Rust.transmute({}, {})", x, parts.join(", "));
        }
        format!("Rust.reinterpret({}, {}, {})", x, self.type_ref(from), self.type_ref(to))
    }

    pub(super) fn call(&mut self, e: &Expr, f: &Expr, args: &Vec<Expr>) -> String {
        let out = self.own_ty(e);
        if let ExprKind::Path(p) = &f.kind {
            let is_local = p.segs.len() == 1 && self.variable(p).is_some();
            if !is_local {
                let n = p.canon.len();
                if n > 1 && (p.canon[n - 2] == "Box" || p.canon[n - 2] == "Pin") && self.cx.calls.get(&f.id).is_none() && !self.cx.res.contains_key(&e.id) {
                    if self.cx.expect.get(&e.id).is_some_and(|t| show(&self.cx.exact(t)) != show(&self.exact_ty(e))) {
                        // The box itself gets coerced; its contents must not be, twice over.
                        self.cx.expect.remove(&args[0].id);
                    }
                    let place = self.cx.expect.get(&e.id).map(|t| self.cx.full(t)).unwrap_or(out.clone());
                    if p.canon[n - 1] == "leak" && matches!(&place, Ty::RefMut(x) if is_boxed_dyn(x)) {
                        return format!("Rust::Cell.new({})", strip_parens(&self.val(&args[0])));
                    }
                    if !self.cx.low && ["leak", "into_raw"].contains(&p.canon[n - 1].as_str()) && self.kind(&self.own_ty(&args[0])) == Kind::Value {
                        self.wants_low = true;
                    }
                    if is_slice(&strip(&self.own_ty(e))) && con_name(&self.ty(&args[0])) == "str" {
                        return format!("{}.bytes", atom(&self.rv(&args[0])));
                    }
                    let mut v = self.val(&args[0]);
                    if is_con(&out, "Iter") && (self.own_ways || self.found.is_known("held closures")) && is_con(&self.own_ty(&args[0]), "Iter") {
                        v = format!("{}.housed", atom(&v)); // a Box of an adapter, see `housed`
                    }
                    let copy = if p.canon[n - 1] == "from" { self.owned_list(&v, &self.own_ty(&args[0]), &strip(&out)) } else { None };
                    let of = self.own_ty(&args[0]);
                    return if p.canon[n - 2] == "Pin" || p.canon[n - 1] == "from" && is_held(&of) { v } else { self.boxed_up(copy.unwrap_or(v), &out) };
                }
                if self.cx.res.contains_key(&e.id) {
                    let name = if self.cx.box_from(p).is_some() { "into".to_string() } else { p.canon[p.canon.len() - 1].clone() };
                    return self.method(e, &args[0], &name, &args[1..].to_vec(), false);
                }
                if let Some(c) = self.cx.calls.get(&f.id).cloned() {
                    let c = self.cx.close(&c);
                    let sig = self.cx.sigs[c.sig].clone();
                    if sig.self_kind == SelfKind::Static {
                        if sig.owner == "mem" && ["swap", "replace", "take"].contains(&sig.name.as_str()) {
                            if let Some(s) = self.trade_boxes(&sig.name, args) {
                                return s;
                            }
                            if let Some(s) = self.trade_places(&sig.name, args) {
                                return s;
                            }
                        }
                        self.check_known(&sig, args, None, e.line);
                        self.watch_tree(&sig, &out, e.line);
                        if sig.owner == "Rc" && sig.name == "from" && !sig.user && is_con(&self.own_ty(&args[0]), "Rc") && is_con(&strip(&payload(&self.own_ty(&args[0]))[0]), "str") && is_slice(&strip(&payload(&out)[0])) {
                            // Rc<str> to Rc<[u8]>
                            return format!("{}.as_bytes", atom(&self.val(&args[0])));
                        }
                        let made = if !sig.user && sig.params.iter().any(|p| is_fn(p)) {
                            self.with_block(&c, "", args, &out)
                        } else {
                            self.lend_copies(&c, &args.iter().collect::<Vec<_>>(), None);
                            let mut vals = self.vals(args);
                            if self.cx.low && ["Rc", "Weak"].contains(&sig.owner.as_str()) {
                                // `Arc::strong_count(&x)`, where a reference to an Arc is a cell with the Arc in it.
                                for ((a, v), p) in args.iter().zip(vals.iter_mut()).zip(&sig.params) {
                                    if matches!(p, Ty::Ref(_)) && matches!(self.own_ty(a), Ty::Ref(x) if self.is_placed(&x)) {
                                        *v = format!("{}.v", atom(v));
                                    }
                                }
                            }
                            if sig.name == "from" && !sig.user && args.len() == 1 {
                                if let Some(copy) = self.owned_list(&vals[0], &self.own_ty(&args[0]), &out) {
                                    if sig.owner == "Vec" {
                                        return copy;
                                    }
                                    vals[0] = copy;
                                }
                                if sig.owner == "Rc" && is_held(&self.own_ty(&args[0])) && !is_held(&self.cx.full(&c.args[0])) {
                                    vals[0] = format!("{}.v", atom(&vals[0])); // the Box stays behind
                                }
                            }
                            self.modest = !args.is_empty() && self.is_modest(&args[0]);
                            // The kind of a Lazy is only a mark.
                            let out = if sig.name == "default" && is_con(&out, "Lazy") { self.cx.exact(&self.cx.types[e.id]) } else { out.clone() };
                            self.anew = if sig.rb == "$1.$U" { self.anew(e, &args[0]) } else { String::new() };
                            let mut made = if args.len() > sig.params.len() && self.cx.defs[c.sig].rest.is_none() { self.with_more(&sig, args, &vals, e.line) } else { self.static_call(&c, &vals, &out, e.line) };
                            if made.contains(", :rc, ") && is_arc(&self.cx.exact(&self.cx.types[e.id])) {
                                made = made.replace(", :rc, ", ", :arc, "); // each has its own lines in std
                            }
                            self.modest = false;
                            let room = |t: &Ty| matches!(peel(t), Ty::Con(n, _) if n == "String" || n == "VecDeque" || n == "Vec" && !is_slice(t));
                            if self.cx.low && sig.owner == "mem" && ["swap", "replace", "take"].contains(&sig.name.as_str()) && room(&c.args[0]) {
                                // What pointers into them lead to moves along.
                                made = if sig.name == "swap" { made.replacen("swap(", "trade_places(", 1) } else { made.replacen("replace(", "trade(", 1) };
                            }
                            // What asks only about the type still has its argument worked out.
                            if !sig.user && sig.name.ends_with("_of_val") && !made.contains(&vals[0]) && !self.is_idle(&args[0]) {
                                format!("({}; {})", vals[0], made)
                            } else {
                                made
                            }
                        };
                        let made = match iter_name(&sig.owner, &sig.name, &out) {
                            Some(called) if self.found.is_known_for_all("iterators") => format!("{}.called(\"{}\")", atom(&made), called),
                            _ => made,
                        };
                        return if sig.user { made } else { self.owning(made, &out) };
                    }
                    let mut have = self.own_ty(&args[0]);
                    let twice = matches!(&have, Ty::RefMut(x) if matches!(&**x, Ty::RefMut(_)));
                    // `T::get(self)` in an `impl<T: Get> Get for &mut T`: more of a reference than the method wants.
                    let more = sig.user && layers(&self.cx.full(&have)) > layers(&self.cx.full(&c.self_ty)) + (sig.self_kind != SelfKind::Value) as usize;
                    let twice = twice && sig.user && (more || !self.uses_me(&c));
                    // The method is one of Integer's, and a reference to a number may be a cell here.
                    let bare = matches!(&have, Ty::Ref(x) if self.is_placed(x)) && !(sig.user && (self.takes_cell(&c) || !self.cell_types(&self.cx.exact(&c.self_ty)).is_empty()));
                    let recv = match &args[0].kind {
                        // `Shape::name(&&mut shape)`: as many of them as are too many.
                        _ if more && layers(&self.cx.full(&have)) > layers(&self.cx.full(&c.self_ty)) + 2 && matches!(have, Ty::Ref(_) | Ty::RefMut(_)) => {
                            let mut arg = &args[0];
                            let much = |t: &Ty, cx: &Cx| layers(&cx.full(t)) > layers(&cx.full(&c.self_ty)) + (sig.self_kind != SelfKind::Value) as usize;
                            while let (ExprKind::Ref(_, inner), true) = (&arg.kind, much(&have, &self.cx)) {
                                arg = inner;
                                have = self.own_ty(arg);
                            }
                            let mut recv = self.val(arg);
                            while let (Ty::Ref(x) | Ty::RefMut(x), true) = (&have, much(&have, &self.cx)) {
                                recv = self.step(recv, &have);
                                have = *x.clone();
                            }
                            if self.uses_me(&c) { recv } else { self.coerce(recv, &have, &c.self_ty) }
                        }
                        // `Access::next(&mut map)`, where map is itself a `&mut Map`.
                        ExprKind::Ref(true, inner) if twice => self.val(inner),
                        _ if twice => format!("{}.v", atom(&self.val(&args[0]))),
                        _ if more && matches!(&have, Ty::Ref(x) if matches!(&**x, Ty::RefMut(_))) && !self.uses_me(&c) => {
                            let recv = self.val(&args[0]);
                            let recv = self.coerce(recv, &strip_ref(&have), &c.self_ty);
                            have = ref_to(c.self_ty.clone());
                            recv
                        }
                        ExprKind::Ref(false, inner) if bare => self.hold(inner),
                        _ if bare => format!("{}.v", atom(&self.val(&args[0]))),
                        _ => self.val(&args[0]),
                    };
                    if !sig.user && sig.name == "type_id" {
                        let given = self.cx.exact(&self.cx.types[args[0].id]);
                        return self.id_by_path(&c, &recv, &given);
                    }
                    if sig.user && sig.name == "by_ref" && sig.trait_name.starts_with("std::") && matches!(&have, Ty::RefMut(x) if is_boxed_dyn(x)) {
                        return recv;
                    }
                    let kept = |t: &Ty| is_con(&strip_ref(t), "ManuallyDrop") && !is_con(&c.self_ty, "ManuallyDrop");
                    let (recv, have) = if sig.user && kept(&have) { (format!("{}.v", atom(&recv)), peel(&payload(&strip_ref(&have))[0])) } else { (recv, have) };
                    // (A `Pin<Box<i32>>` is that Box here, too.)
                    let of_held = is_held(&c.self_ty) || is_mark(&c.self_ty, "Pin") && is_held(&peel_one(&c.self_ty));
                    // `i32::set(&mut p)`, for a P that derefs to an i32: the place is that of the number.
                    let led = match &have {
                        Ty::RefMut(x) if sig.user && self.uses_me(&c) && !is_dyn(&c.self_ty) => {
                            (is_held(x) && !of_held || self.cx.is_user(&con_name(x))) && !matches!(**x, Ty::Ref(_) | Ty::RefMut(_)) && peel(x) != peel(&c.self_ty) && self.cx.deref_step(x).is_some()
                        }
                        _ => false,
                    };
                    let recv = if led { self.coerce(recv, &have, &mut_to(c.self_ty.clone())) } else { recv };
                    let mut vals = self.vals(&args[1..].to_vec());
                    if sig.user && self.uses_me(&c) && (!is_word(&recv) || self.nested_cells(&c)) {
                        let given = vals.join(" ");
                        let (x, me) = (free_name("x", &given), free_name("me", &given));
                        vals.insert(0, me.clone());
                        return format!("{}({}) {{ |{}, {}| {} }}", crate::program::on(&c), recv, x, me, self.call_sig(&c, &x, &vals, &out));
                    }
                    if sig.user && self.uses_me(&c) {
                        let tmp = if is_word(&recv) { recv.clone() } else { self.temp() };
                        let first = if tmp == recv { recv.clone() } else { format!("({} = {})", tmp, recv) };
                        vals.insert(0, tmp);
                        let object = self.inside_of(atom(&first), &c);
                        return self.call_sig(&c, &object, &vals, &out);
                    }
                    if !sig.user && args.len() > 1 && is_fn(&sig.params[sig.params.len() - 1]) {
                        return self.with_block(&c, &recv, &args[1..].to_vec(), &out);
                    }
                    let holder = con_name(&strip_ref(&have));
                    // `Shape::area(&held)` with a ManuallyDrop<Rc<Square>>.
                    // `Slice::len(&list)` with a list of the program's own that derefs to a Slice.
                    let own = con_name(&c.self_ty);
                    // (Or a `P<P<u8>>`, where that of a `P<u8>` is meant.)
                    let further = holder != own || sig.user && !self.arrived(&strip_ref(&have), &c.self_ty);
                    let leads = self.cx.is_user(&holder) && !is_dyn(&c.self_ty) && self.cx.deref_step(&strip_ref(&have)).is_some();
                    let held = (leads || is_guard(&holder) || ["Rc", "Lazy", "Cow", "ManuallyDrop"].contains(&holder.as_str())) && further || is_held(&strip_ref(&have)) && !of_held;
                    let (mut recv, mut from) = (recv, strip_ref(&have));
                    while let (Ty::Ref(x) | Ty::RefMut(x), true) = (&from, sig.user && held && layers(&from) > layers(&c.self_ty)) {
                        // `T::go(&same(&rc))`
                        recv = self.step(recv, &from);
                        from = *x.clone();
                    }
                    // (`Hasher::write_u8(r, 1)` with a `&mut Box<dyn Hasher>`: the Box can be replaced, so that is a cell with the object in it.)
                    let in_cell = sig.self_kind == SelfKind::Mut && !twice && matches!(&have, Ty::RefMut(x) if is_dyn(&peel(x)) && is_boxed_dyn(x));
                    let recv = if sig.user && !held && in_cell {
                        self.step(recv, &have)
                    } else if sig.user && !held { recv } else { self.coerce(recv, &from, &c.self_ty) };
                    return self.call_path(&c, &recv, &have, &vals, &out, e.line);
                }
                if let Some(c) = self.cx.value_ctor(&p.canon) {
                    let name = self.ctor_name(&out, &c.variant, true);
                    return format!("{}[{}]", name, self.vals(args).join(", "));
                }
            }
        }
        let spent = match &f.kind {
            ExprKind::Path(p) if p.segs.len() == 1 => self.variable(p).map(|n| self.single_use.contains(&n)).unwrap_or(false),
            _ => false,
        };
        if self.any_drop && (spent || self.cx.once.contains(&e.id)) && !matches!(self.own_ty(f), Ty::Ref(_) | Ty::RefMut(_)) {
            // This uses the closure up, and what it owns goes with it. (Not where F is a `&mut` to one.)
            let mut vals = vec![self.val(f)];
            vals.extend(self.vals(args));
            return format!("Rust.call_once({})", vals.join(", "));
        }
        if self.any_drop && is_closure(f) {
            // `(move || eat(x))()` uses itself up as well.
            let outer = std::mem::replace(&mut self.eats, false);
            let mut made = self.val(f);
            let t = self.own_ty(f);
            if std::mem::replace(&mut self.eats, outer) {
                let args = self.vals(args);
                return format!("Rust.call_once({})", std::iter::once(made).chain(args).collect::<Vec<_>>().join(", "));
            }
            if self.needs_drop(&t) {
                let tmp = self.temp();
                self.temps.push(tmp.clone());
                self.on_exit(&tmp, &t);
                made = format!("{} = {}", tmp, made);
            }
            return format!("({}).({})", made, self.vals(args).join(", "));
        }
        let s = self.hold(f);
        let s = match self.cx.chains.get(&e.id).cloned() {
            Some(chain) => {
                let by_mut = !self.changed_by_calls.is_empty() && chain.iter().any(|t| self.changed_by_calls.contains(&con_name(&strip_ref(t))));
                let outer = std::mem::replace(&mut self.writing, by_mut);
                let s = self.follow(s, f, &chain);
                self.writing = outer;
                s
            }
            None => s,
        };
        format!("{}.({})", atom(&s), self.vals(args).join(", "))
    }

    // Iterators that are values to Ruby, so that `&mut` to one is a cell: ranges and enums.
    pub(super) fn steps_in_place(&self, t: &Ty) -> bool {
        let t = self.cx.full(t);
        is_range(&t) || self.cx.enums.contains_key(&con_name(&t)) && self.cx.has_impl(&t, "Iterator")
    }

    pub(super) fn iter_cell(&self, cell: &str, t: &Ty) -> String {
        let t = self.cx.full(t);
        let item = payload(&t).first().map(|x| if is_nonzero(x) { payload(x)[0].clone() } else { x.clone() });
        if (con_name(&t) == "RangeInclusive" || con_name(&t) == "RangeFrom") && item.as_ref().is_some_and(|x| is_int(&con_name(x))) {
            return format!("Rust.range_iter({}, :{}{})", cell, con_name(&item.unwrap()), if self.unchecked { ", true" } else { "" });
        }
        format!("Rust.{}({})", if is_range(&t) { "range_iter" } else { "iter_cell" }, cell)
    }

    // A range that only says which part of a slice is meant: `..n` may as well start at 0.
    pub fn slice_range(&mut self, e: &Expr) -> String {
        match &e.kind {
            ExprKind::Range(None, Some(b), incl) => {
                let hi = self.rv(b);
                format!("(0{}{})", if *incl { ".." } else { "..." }, atom(&hi))
            }
            _ => {
                let s = self.rv(e);
                if is_range(&self.ty(e)) || is_bounds(&self.ty(e)) { s } else { format!("Rust.span_of({})", s) }
            }
        }
    }

    pub(super) fn range_lit(&mut self, lo: Option<String>, hi: Option<String>, incl: bool, t: &Ty) -> String {
        let item = payload(t).first().map(|t| con_name(t)).unwrap_or("usize".to_string());
        let dots = if incl { ".." } else { "..." };
        if self.needs_drop(t) || self.inside("trait object", t, &|_| true, &|x| is_dyn(&peel(x))) {
            let or_nil = |x: Option<String>| x.unwrap_or("nil".to_string());
            return format!("Rust::Span.new({}, {}, {})", or_nil(lo), or_nil(hi), !incl);
        }
        // Ruby will not make a range of things it cannot compare.
        let safe = is_int(&item) || ["char", "str", "String", "()"].contains(&item.as_str()) || lo.is_none() || hi.is_none();
        match (lo, hi) {
            (Some(a), Some(b)) if !safe && self.loud_order => format!("Rust::Span.new({}, {}, {})", a, b, !incl), // Range.new would compare
            (Some(a), Some(b)) if !safe => format!("Rust.range({}, {}, {})", a, b, !incl),
            (Some(a), Some(b)) => format!("({}{}{})", atom(&a), dots, atom(&b)),
            (Some(a), None) => format!("({}..)", atom(&a)),
            (None, Some(b)) => format!("(nil{}{})", dots, atom(&b)),
            (None, None) => "(nil..)".to_string(),
        }
    }
}
