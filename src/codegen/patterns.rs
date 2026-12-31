// Patterns, and what goes by them: `match`, `if let`, parameters.
use super::*;
use crate::captures::Step;

pub(super) fn has_binds(p: &Pat) -> bool {
    p.has(&|x| matches!(x.kind, PatKind::Bind(_, _, _, _)))
}

// Does it say `ref`?
pub(super) fn binds_by_ref(p: &Pat) -> bool {
    p.has(&|x| matches!(&x.kind, PatKind::Bind(_, _, by, _) if *by != RefKind::Move))
}

pub fn walk_binds(p: &Pat, f: &mut dyn FnMut(&Pat, &str)) {
    if let PatKind::Bind(name, _, _, _) = &p.kind {
        f(p, name);
    }
    // Alternatives all bind the same.
    let some = if let PatKind::Or(_) = &p.kind { 1 } else { usize::MAX };
    p.parts().into_iter().take(some).for_each(|x| walk_binds(x, f));
}

// Does it say `_` somewhere below the top?
pub(super) fn has_wild(p: &Pat) -> bool {
    match &p.kind {
        PatKind::Tuple(ps) | PatKind::Slice(ps) | PatKind::Or(ps) | PatKind::TupleStruct(_, ps) => ps.iter().any(|p| matches!(p.kind, PatKind::Wild) || has_wild(p)),
        PatKind::Struct(_, fs) => fs.iter().any(|f| has_wild(&f.pat)),
        PatKind::Ref(p) => has_wild(p),
        _ => false,
    }
}

// `a | b | c`, one by one.
pub(super) fn either(p: &Pat) -> Vec<&Pat> {
    match &p.kind {
        PatKind::Or(ps) => ps.iter().flat_map(either).collect(),
        _ => vec![p],
    }
}

// `A(x) | B(x)` nested anywhere: every way to pick one alternative each time. If the pattern has any
// variables, Ruby does not allow `_` in alternatives either.
pub(super) fn spread(p: &Pat) -> Vec<Pat> {
    spread_in(p, has_binds(p), false)
}

// (`all`: also those that make no difference to what is bound.)
pub(super) fn spread_in(p: &Pat, binds: bool, all: bool) -> Vec<Pat> {
    let spread = |p: &Pat| spread_in(p, binds, all);
    let with = |kind: PatKind| Pat { id: p.id, line: p.line, kind };
    let product = |ps: &Vec<Pat>| {
        let mut rows: Vec<Vec<Pat>> = vec![Vec::new()];
        for x in ps {
            let mut next = Vec::new();
            let alts = spread(x);
            for r in &rows {
                for alt in &alts {
                    let mut row = r.clone();
                    row.push(alt.clone());
                    next.push(row);
                }
            }
            rows = next;
        }
        rows
    };
    match &p.kind {
        PatKind::Bind(n, m, k, Some(x)) => spread(x).into_iter().map(|a| with(PatKind::Bind(n.clone(), *m, *k, Some(Box::new(a))))).collect(),
        PatKind::Or(alts) if all || has_binds(p) || binds && has_wild(p) => alts.iter().flat_map(|a| spread(a)).collect(),
        PatKind::Tuple(ps) => product(ps).into_iter().map(|r| with(PatKind::Tuple(r))).collect(),
        PatKind::Slice(ps) => product(ps).into_iter().map(|r| with(PatKind::Slice(r))).collect(),
        PatKind::TupleStruct(s, ps) => product(ps).into_iter().map(|r| with(PatKind::TupleStruct(s.clone(), r))).collect(),
        PatKind::Struct(s, fs) => {
            let pats: Vec<Pat> = fs.iter().map(|f| f.pat.clone()).collect();
            let mut out = Vec::new();
            for row in product(&pats) {
                let fields = fs.iter().zip(row).map(|(f, pat)| FieldPat { name: f.name.clone(), pat }).collect();
                out.push(with(PatKind::Struct(s.clone(), fields)));
            }
            out
        }
        PatKind::Ref(x) => spread(x).into_iter().map(|a| with(PatKind::Ref(Box::new(a)))).collect(),
        _ => vec![p.clone()],
    }
}

// Whether one value might fit two of these.
pub(super) fn may_overlap(ps: &Vec<Pat>) -> bool {
    ps.iter().enumerate().any(|(i, a)| ps[..i].iter().any(|b| !apart(a, b)))
}

pub(super) fn apart(a: &Pat, b: &Pat) -> bool {
    match (&a.kind, &b.kind) {
        (PatKind::Lit(x), PatKind::Lit(y)) => format!("{:?}", x.kind) != format!("{:?}", y.kind),
        (PatKind::Ref(x), PatKind::Ref(y)) => apart(x, y),
        (PatKind::Bind(_, _, _, Some(x)), _) => apart(x, b),
        (_, PatKind::Bind(_, _, _, Some(y))) => apart(a, y),
        (PatKind::Tuple(xs), PatKind::Tuple(ys)) | (PatKind::Slice(xs), PatKind::Slice(ys)) => xs.len() == ys.len() && xs.iter().zip(ys).any(|(x, y)| apart(x, y)),
        (PatKind::TupleStruct(m, xs), PatKind::TupleStruct(n, ys)) => m.last() != n.last() || xs.len() == ys.len() && xs.iter().zip(ys).any(|(x, y)| apart(x, y)),
        (PatKind::Path(x), PatKind::Path(y)) => x.segs.last() != y.segs.last(),
        (PatKind::Path(x), PatKind::TupleStruct(n, _) | PatKind::Struct(n, _)) | (PatKind::TupleStruct(n, _) | PatKind::Struct(n, _), PatKind::Path(x)) => x.segs.last() != n.last(),
        (PatKind::Struct(m, _), PatKind::Struct(n, _) | PatKind::TupleStruct(n, _)) | (PatKind::TupleStruct(m, _), PatKind::Struct(n, _)) => m.last() != n.last(),
        _ => false,
    }
}

// `x`, `x_2` and `x_3` are all called x in the Rust.
fn same_stem(a: &str, b: &str) -> bool {
    let stem = |s: &str| match s.rsplit_once('_') {
        Some((x, n)) if !x.is_empty() && !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()) => x.trim_end_matches('_').to_string(),
        _ => s.trim_end_matches('_').to_string(),
    };
    stem(a) == stem(b)
}

// Where this value can be found again: `x`, `@x` or `(x = f(y))`.
fn place_of(v: &str) -> Option<String> {
    let inner = strip_parens(v);
    let name = if inner.len() < v.len() { inner.split_once(" = ")?.0 } else { v };
    if is_word(name.strip_prefix('@').unwrap_or(name)) { Some(name.to_string()) } else { None }
}

fn plain_name(e: &Expr) -> Option<&str> {
    match &e.kind {
        ExprKind::Path(p) if p.segs.len() == 1 => Some(&p.segs[0]),
        _ => None,
    }
}

// Does the pattern bring in a variable that may get the name of this one?
fn binds_stem(p: &Pat, name: &str) -> bool {
    let mut found = false;
    walk_binds(p, &mut |_, n| found = found || same_stem(&ident(n), name));
    found
}

// `n = n.deep_dup if t.shared?`, and behind that the name of the type, where a part is moved out of a Ty: stays only if its clones are shared. Only at the end is that known.
pub(crate) fn settle_shared(text: String, shares: &mut dyn FnMut(&str) -> bool) -> String {
    if !text.contains('\u{E}') {
        return text;
    }
    let mut parts = text.split('\u{E}');
    let mut out = String::with_capacity(text.len());
    let mut before = parts.next().unwrap();
    for part in parts {
        let (name, mut rest) = part.split_once('\u{F}').unwrap();
        if !shares(name) {
            let line = before.rfind('\n').map_or(0, |i| i + 1);
            let equals = line + before[line..].rfind(" = ").unwrap();
            let from = before[line..equals].rfind(|c: char| c != '_' && !c.is_ascii_alphanumeric()).map_or(line, |i| line + i + 1);
            before = &before[..from];
            if let Some(more) = rest.strip_prefix("; ") {
                rest = more;
            } else if rest.starts_with('\n') {
                before = before.trim_end_matches(' ').trim_end_matches('\n');
            } else if before.ends_with("; ") {
                before = &before[..before.len() - 2];
            }
        }
        out.push_str(before);
        before = rest;
    }
    out.push_str(before);
    out
}

// `Ty::Con[n, _]`: the class, the names and which fields they are for, if that is all it says. Ruby makes an array of all the fields to
// match them (`deconstruct`), after asking whether there is such a method; reading the one that is wanted costs a quarter.
fn plain_fields(s: &str) -> Option<(String, Vec<String>, Vec<String>)> {
    let (class, items) = s.strip_suffix(']')?.split_once('[')?;
    if !class.split("::").all(is_word) {
        return None;
    }
    let mut names = Vec::new();
    let mut fields = Vec::new();
    let all = items.split(", ").collect::<Vec<_>>();
    for (i, x) in all.iter().enumerate() {
        if *x == "*" && i + 1 == all.len() {
            break;
        }
        if !is_word(x) || ["nil", "true", "false"].contains(x) || x.starts_with(|c: char| c.is_ascii_uppercase()) {
            return None;
        }
        if *x != "_" {
            names.push(x.to_string());
            fields.push(format!("_{}", i));
        }
    }
    Some((class.to_string(), names, fields))
}

// `case x`, and each arm with what it does. If all there is to see is which class it is, Ruby finds `when` faster than `in`.
// (`strict`: the bytes of an enum may have been written one by one, and then it may be none of them. Only `in` complains.)
fn case_text(subject: &str, arms: Vec<(String, String)>, strict: bool) -> String {
    let class = |h: &str| h.strip_prefix("in ").is_some_and(|h| h.split(" | ").all(|c| c.starts_with(|x: char| x.is_ascii_uppercase()) && c.split("::").all(is_word)));
    let classes = !strict && arms.iter().all(|(h, _)| h == "else" || class(h));
    let mut out = format!("case {}", subject);
    for (head, body) in arms {
        let head = if classes && head != "else" { format!("when {}", head["in ".len()..].replace(" | ", ", ")) } else { head };
        if body.contains("\n") || plain(&head).len() + plain(&body).len() > 100 {
            out.push_str(&format!("\n{}\n{}", head, indent(&body)));
        } else if head == "else" {
            out.push_str(&format!("\nelse {}", body));
        } else {
            out.push_str(&format!("\n{} then {}", head, body));
        }
    }
    out.push_str("\nend");
    out
}

// The old value without those parts. Whatever comes is all there, so the flags go down, and before a destructor may panic.
pub(super) fn without(old: &str, lost: &[Lost], tmp: &str) -> String {
    if tmp.is_empty() {
        return lost.iter().fold(old.to_string(), |old, l| format!("Rust.overlook({}, {})", old, l.way));
    }
    format!("({} = {}; {}{})", tmp, old, lost.iter().map(|l| l.taken_from(tmp, true)).collect::<String>(), tmp)
}

// A part of an old value that nobody drops, where a new one comes.
pub(super) struct Lost {
    way: String, // empty for all of it
    always: bool,
    pub(super) moved: String, // the flag that says so otherwise
}

impl Lost {
    pub(super) fn taken_from(&self, place: &str, is_copy: bool) -> String {
        let what = if self.way.is_empty() { "nil".to_string() } else { format!("Rust.overlook({}, {})", place, self.way) };
        let act = if is_copy { format!("{} = {}", place, what) } else { what };
        match (self.moved.as_str(), self.always) {
            ("", _) => format!("{}; ", act),
            (flag, true) => format!("{}; {} = nil; ", act, flag),
            (flag, false) => format!("({}) if {}; {} = nil; ", act, flag, flag),
        }
    }
}

impl Gen {
    // Is this what a `Holder<dyn Tr>` ends in, while that may be somebody's `Holder<T>`? See `Rust.tail`.
    fn is_tail(&self, p: &Pat) -> bool {
        matches!(&p.kind, PatKind::Bind(_, _, _, None)) && self.found.is_known("tails") && matches!(self.cx.full(&self.cx.types[p.id]), Ty::Ref(t) | Ty::RefMut(t) if is_dyn(&t))
    }

    pub(super) fn needs_ref(&self, p: &Pat) -> bool {
        if self.is_tail(p) {
            return true;
        }
        let by = self.cx.ref_binds.get(&p.id);
        let t = self.cx.full(&self.cx.types[p.id]);
        if let (Some(RefKind::Ref), Ty::Ref(x)) = (by, &t) {
            return self.is_placed(x); // somebody asks where such a thing is
        }
        if by != Some(&RefKind::Mut) {
            return false;
        }
        match t {
            Ty::RefMut(t) => self.kind(&t) != Kind::InPlace,
            _ => false,
        }
    }

    // `Some(&mut x)`: the binding is the value behind the cell.
    pub(super) fn reads_cell(&self, p: &Pat) -> bool {
        match (&p.kind, self.cx.full(&self.cx.types[p.id])) {
            (PatKind::Ref(_), Ty::RefMut(t)) => self.kind(&t) != Kind::InPlace,
            (PatKind::Ref(_), Ty::Ref(t)) => self.is_placed(&t),
            _ => false,
        }
    }

    pub(super) fn holder(&mut self, holder: &mut String) {
        if holder.is_empty() {
            *holder = self.temp();
        }
    }

    // A pattern below the top: what it looks at may still be in its cell.
    pub(super) fn nested(&mut self, p: &Pat) -> String {
        let s = self.pat(p);
        let t = self.cx.lent(&self.cx.types[p.id]);
        let cell = self.cx.behind_mut.contains(&p.id) && self.kind(&t) != Kind::InPlace || self.cx.behind_ref.contains(&p.id) && self.is_placed(&t);
        if cell { format!("Rust::Cellular[{}]", s) } else { s }
    }

    pub(super) fn sub_pat(&mut self, p: &Pat, holder: &mut String, key: &str) -> String {
        if self.needs_ref(p) {
            if let PatKind::Bind(name, _, _, sub) = &p.kind {
                self.holder(holder);
                let ruby = self.declare(name, false, p.id);
                self.prologue.push(if self.is_tail(p) { format!("{} = Rust.tail_at({}, {})", ruby, holder, key) } else { format!("{} = {}.ref_at({})", ruby, holder, key) });
                if let Some(s) = sub {
                    return self.nested(s);
                }
            }
            return "_".to_string();
        }
        if self.reads_cell(p) {
            if let PatKind::Ref(inner) = &p.kind {
                let s = self.pat(inner);
                // The keys of a map come without a place even where somebody asks for those of others.
                let shared = matches!(self.cx.full(&self.cx.types[p.id]), Ty::Ref(_));
                match &inner.kind {
                    PatKind::Bind(_, _, _, None) if shared => {
                        self.prologue.push(format!("{} = Rust.deref({})", s, s));
                        return s;
                    }
                    PatKind::Lit(_) | PatKind::Range(_, _, _) if shared => return format!("(Rust::Cellular[{}] | {})", s, s),
                    _ => {}
                }
                return format!("Rust::Cellular[{}]", s);
            }
        }
        if self.cx.behind_mut.contains(&p.id) || self.cx.behind_ref.contains(&p.id) {
            return self.nested(p);
        }
        // `state @ State::Open { .. }` takes all of it, too.
        if let (PatKind::Bind(_, _, _, sub), false) = (&p.kind, self.keep_whole) {
            let t = self.cx.full(&self.cx.types[p.id]);
            let rest = sub.as_ref().is_some_and(|s| matches!(&s.kind, PatKind::Rest));
            if !rest && self.needs_drop(&t) {
                self.holder(holder);
                self.takes.push(format!("{}.move_out({})", holder, key));
            }
        }
        let s = self.pat(p);
        if let (PatKind::Bind(_, _, RefKind::Move, _), Some((names, near))) = (&p.kind, self.parent.clone()) {
            // It is moved out of something that may have been cloned, and clones share what is in there.
            let t = self.cx.full(&self.cx.types[p.id]);
            if self.only_test || self.only_read.contains(&p.id) || self.cx.ref_binds.contains_key(&p.id) || self.cx.is_copy(&t) || matches!(t, Ty::Ref(_) | Ty::RefMut(_)) {
            } else if near && is_word(&s) {
                self.holder(holder);
                self.takes.push(format!("{} = {}.deep_dup if {}.shared?\u{E}{}\u{F}", s, s, holder, names[0]));
            } else {
                self.changed_enums.extend(names);
            }
        }
        match &p.kind {
            PatKind::Or(_) => format!("({})", s),
            _ => s,
        }
    }

    pub(super) fn pat_seq(&mut self, items: &Vec<Pat>, holder: &mut String, array: bool, size: Option<usize>) -> String {
        let mut parts = Vec::new();
        let rest = items.iter().position(|p| match &p.kind {
            PatKind::Rest => true,
            PatKind::Bind(_, _, _, Some(s)) => match &s.kind {
                PatKind::Rest => true,
                _ => false,
            },
            _ => false,
        });
        let depth = self.scopes.len() - 1;
        let mut behind = Vec::new(); // what is there to drop before each item after the `..`
        for (i, p) in items.iter().enumerate() {
            if array && self.any_drop && rest.is_some_and(|r| i > r) {
                behind.push(self.scopes[depth].drops.len());
            }
            let key = match rest {
                Some(r) if i > r => size.map_or_else(|| format!("-{}", items.len() - i), |n| (n + i - items.len()).to_string()),
                _ => i.to_string(),
            };
            let window = match self.cx.full(&self.cx.types[p.id]) {
                Ty::RefMut(_) => true,
                Ty::Ref(_) => self.cx.low,
                _ => false,
            };
            if let (PatKind::Bind(name, _, _, Some(_)), true, true) = (&p.kind, rest == Some(i), window) {
                // `rest @ ..` of a `&mut [T]` is a window, not a copy. So it is of a `&[T]`, where somebody may ask for its address.
                self.holder(holder);
                let ruby = self.declare(name, false, p.id);
                self.prologue.push(format!("{} = {}.slice_mut({}...{}.size - {})", ruby, holder, i, holder, items.len() - i - 1));
                parts.push("*".to_string());
                continue;
            }
            let t = self.cx.full(&self.cx.types[p.id]);
            if let (PatKind::Bind(name, m, _, Some(_)), true, true) = (&p.kind, rest == Some(i), !self.keep_whole && self.needs_drop(&t)) {
                self.holder(holder);
                self.takes.push(format!("{}.move_rest({}, {})", holder, i, items.len() - i - 1));
                parts.push(format!("*{}", self.declare_pat(p, name, *m)));
                continue;
            }
            let taken = self.takes.len();
            parts.push(self.sub_pat(p, holder, &key));
            if array && self.takes.len() > taken && !matches!(p.kind, PatKind::Bind(_, _, _, None)) {
                self.holder(holder);
                self.takes.push(format!("{}.broken_at({})", holder, key));
            }
        }
        if behind.len() > 1 {
            // rustc brings in the variables after a `..` from the last item on, and that is seen when they go.
            let mut runs: Vec<Vec<String>> = Vec::new();
            for at in behind.into_iter().rev() {
                runs.push(self.scopes[depth].drops.split_off(at));
            }
            self.scopes[depth].drops.extend(runs.concat());
        }
        parts.join(", ")
    }

    pub(super) fn pat(&mut self, p: &Pat) -> String {
        if matches!(&p.kind, PatKind::TupleStruct(_, _) | PatKind::Struct(_, _)) && self.binds_mut(p) {
            let t = self.cx.full(&self.cx.types[p.id]);
            self.poke(&t);
            self.changed_enums.insert(con_name(&peel(&t)));
        }
        let place = std::mem::take(&mut self.looked_in);
        let mut holder = place.clone();
        let outer = self.parent.clone();
        if let PatKind::TupleStruct(_, _) | PatKind::Struct(_, _) = &p.kind {
            let name = con_name(&peel(&self.cx.full(&self.cx.types[p.id])));
            self.parent = match (self.shares_clones(&name), outer.clone()) {
                (true, None) => Some((vec![name], true)),
                (true, Some((all, _))) => Some(([all, vec![name]].concat(), false)),
                (false, all) => all.map(|(all, _)| (all, false)),
            };
        } else if let (PatKind::Tuple(_) | PatKind::Slice(_), Some((_, at))) = (&p.kind, &mut self.parent) {
            *at = false;
        }
        let s = match &p.kind {
            PatKind::Wild => "_".to_string(),
            PatKind::Rest => "*".to_string(),
            PatKind::Ref(inner) => {
                let outer = std::mem::replace(&mut self.under_ref, true);
                self.looked_in = place;
                let s = self.pat(inner);
                self.under_ref = outer;
                return s;
            }
            PatKind::Bind(name, m, _, sub) => match sub {
                Some(s) => {
                    if let PatKind::Rest = &s.kind {
                        self.parent = outer;
                        let ruby = self.declare(name, *m, p.id);
                        // The list is a new one, but not what is in it.
                        let t = self.cx.full(&self.cx.types[p.id]);
                        if self.is_copy_object(&t) && !self.under_ref && !self.fresh && self.cx.item_of(&t).is_some_and(|x| self.is_copy_object(&self.cx.full(&x))) {
                            let own = self.copied(&ruby, &t);
                            self.takes.push(format!("{} = {}", ruby, own));
                        }
                        return format!("*{}", ruby);
                    }
                    // What is named inside is a part of what is named here, and not the same thing.
                    self.fresh = false;
                    let inner = self.nested(s);
                    format!("{} => {}", atom(&inner), self.declare_pat(p, name, *m))
                }
                None => {
                    let ruby = self.declare_pat(p, name, *m);
                    let t = self.cx.full(&self.cx.types[p.id]);
                    if self.is_copy_object(&t) && (*m || !self.under_ref) {
                        if !self.fresh || self.under_ref {
                            let own = self.copied(&ruby, &t);
                            self.takes.push(format!("{} = {}", ruby, own));
                        }
                        self.owners.insert(p.id);
                    }
                    ruby
                }
            },
            PatKind::Lit(e) => {
                self.only_test_with = e.id;
                let s = self.expr(e);
                if con_name(&self.ty(e)) == "f32" { format!("^({})", s) } else { s }
            }
            PatKind::Range(lo, hi, incl) => {
                let a = match lo {
                    Some(e) => self.expr(e),
                    None => String::new(),
                };
                let b = match hi {
                    Some(e) => self.expr(e),
                    None => String::new(),
                };
                // Ruby takes literals as they are, constants only pinned.
                let named = [lo, hi].iter().any(|e| matches!(e, Some(e) if !matches!(&e.kind, ExprKind::Int(_, _) | ExprKind::Char(_) | ExprKind::Unary(_, _))));
                format!("{}({}{}{})", if named { "^" } else { "" }, a, if *incl || b.is_empty() { ".." } else { "..." }, b)
            }
            PatKind::Tuple(items) if items.is_empty() => "nil".to_string(),
            PatKind::Tuple(items) if items.len() == 1 && matches!(items[0].kind, PatKind::Rest) => "_".to_string(), // even of ()
            PatKind::Tuple(items) | PatKind::Slice(items) => {
                let inner = self.pat_seq(items, &mut holder, matches!(p.kind, PatKind::Slice(_)), None);
                format!("[{}]", inner)
            }
            PatKind::Path(path) => match self.cx.ctor(&path.canon) {
                Some(c) => self.ctor_pat(&c),
                None => {
                    let e = Expr { id: p.id, line: p.line, kind: ExprKind::Path(path.clone()) };
                    let s = self.path_const(&e, path);
                    // To Ruby, a range as a pattern is anything inside it.
                    if is_range(&self.ty(&e)) { format!("^({}.method(:==))", s) } else { format!("^({})", s) }
                }
            },
            PatKind::TupleStruct(segs, items) => {
                let c = self.cx.ctor(segs).unwrap();
                let name = self.ctor_pat(&c);
                let blank = items.iter().all(|i| match &i.kind {
                    PatKind::Wild | PatKind::Rest => true,
                    _ => false,
                });
                if blank { name } else {
                    let inner = self.pat_seq(items, &mut holder, false, Some(c.fields.len()));
                    format!("{}[{}]", name, inner)
                }
            }
            PatKind::Struct(segs, fields) => {
                let t = self.cx.full(&self.cx.types[p.id]);
                let c = self.cx.braces_ctor(segs, Some(&t)).unwrap();
                let class = self.ctor_pat(&c);
                let mut parts = Vec::new();
                for f in fields {
                    let name = ident(&f.name);
                    let s = self.sub_pat(&f.pat, &mut holder, &format!(":{}", name));
                    if s == "_" {
                        continue;
                    }
                    let name = if is_range(&c.ty) { f.name.clone() } else { name };
                    parts.push(if s == name { format!("{}:", name) } else { format!("{}: {}", name, s) });
                }
                if is_range(&c.ty) {
                    self.parent = outer;
                    return if parts.is_empty() { "_".to_string() } else { format!("{{{}}}", parts.join(", ")) };
                }
                if parts.is_empty() { class } else { format!("{}[{}]", class, parts.join(", ")) }
            }
            PatKind::Or(alts) => {
                let mut parts = Vec::new();
                for a in alts {
                    parts.push(self.pat(a));
                }
                parts.join(" | ")
            }
        };
        self.parent = outer;
        if holder == place { s } else { format!("{} => {}", s, holder) }
    }

    // Patterns always name the general class; specialised versions inherit from it.
    pub(super) fn ctor_pat(&mut self, c: &Ctor) -> String {
        self.ctor_name(&c.ty, &c.variant, false)
    }

    pub fn ctor_name(&mut self, t: &Ty, variant: &str, exact: bool) -> String {
        let name = con_name(t);
        match name.as_str() {
            "Option" | "Result" => return variant.to_string(),
            _ => {}
        }
        let class = if self.cx.is_user(&name) {
            self.use_type(t);
            if exact { self.class_ref(&self.cx.full(t)) } else { type_name(&name) }
        } else {
            format!("Rust::{}", name)
        };
        if variant.is_empty() { class } else { format!("{}::{}", class, type_name(variant)) }
    }

    // The same for the value of `e`: `(x = list.pop)`, if it may be nil instead of None.
    pub(super) fn test_item(&mut self, e: &Expr, v: &str, p: &Pat) -> String {
        let test = self.test_pat(v, p);
        let Some(item) = self.or_nil(e, v) else {
            return test;
        };
        match test.strip_prefix(&format!("({} in Some[", atom(v))).and_then(|s| s.strip_suffix("])")).filter(|s| !s.contains("| Some[")) {
            Some(name) if is_word(name) && name != "_" && name != "nil" && name.starts_with(|c: char| c.is_ascii_lowercase() || c == '_') => format!("({} = {})", name, item),
            Some(parts) if parts.starts_with(['[', '"', ':']) || parts.starts_with(|c: char| c.is_ascii_uppercase() || c.is_ascii_digit()) => format!("({} in {})", item, parts),
            _ => test,
        }
    }

    // `value in pattern`, as a condition. Ruby has no `A(x) | B(x)`, so each way of matching is
    // tried in turn.
    pub(super) fn test_pat(&mut self, v: &str, p: &Pat) -> String {
        self.test_cell(v, p, "")
    }

    pub(super) fn test_cell(&mut self, v: &str, p: &Pat, cell: &str) -> String {
        let alts = spread(p);
        let trying = std::mem::replace(&mut self.trying, true);
        if alts.len() == 1 {
            let p = self.peel_cell(&alts[0], cell);
            self.looked_in = place_of(v).filter(|place| !binds_stem(&p, place)).unwrap_or_default();
            let s = self.pat(&p);
            self.looked_in.clear();
            self.trying = trying;
            return format!("({} in {})", atom(v), s);
        }
        let name = if is_word(v) { v.to_string() } else { self.temp() };
        let mut tests = Vec::new();
        let outer = self.same_names;
        for (i, a) in alts.iter().enumerate() {
            let before = std::mem::take(&mut self.prologue);
            let taken = std::mem::take(&mut self.takes);
            let a = self.peel_cell(a, cell);
            let s = self.pat(&a);
            self.same_names = true;
            let subject = if i == 0 && name != v { format!("({} = {})", name, v) } else { name.clone() };
            let mut acts = std::mem::replace(&mut self.prologue, before);
            acts.extend(std::mem::replace(&mut self.takes, taken));
            let test = format!("({} in {})", subject, s);
            tests.push(if acts.is_empty() { test } else { format!("({} && ({}; true))", test, acts.join("; ")) });
        }
        self.same_names = outer;
        self.trying = trying;
        format!("({})", tests.join(" || "))
    }

    // A block, lambda or method parameter. Anything fancy is taken apart on the first line.
    pub(super) fn param(&mut self, p: &Pat, lines: &mut Vec<String>) -> String {
        match &p.kind {
            // `ref x: T` is still a T that ends here.
            PatKind::Bind(name, _, RefKind::Ref | RefKind::Mut, None) if !self.needs_ref(p) => {
                let ruby = self.declare(name, false, p.id);
                let t = match self.cx.full(&self.cx.types[p.id]) {
                    Ty::Ref(t) | Ty::RefMut(t) => *t,
                    t => t,
                };
                if self.needs_drop(&t) {
                    self.on_exit(&ruby, &t);
                }
                ruby
            }
            PatKind::Bind(name, m, _, None) if !self.needs_ref(p) => self.declare_pat(p, name, *m),
            PatKind::Wild => {
                let t = self.cx.full(&self.cx.types[p.id]);
                if self.needs_drop(&t) {
                    let name = self.temp();
                    self.on_exit(&name, &t);
                    return name;
                }
                "_".to_string()
            }
            PatKind::Ref(inner) if !self.reads_cell(p) => {
                // What is behind a `&` is not for us to drop.
                let scope = self.scopes.len() - 1;
                let before = self.scopes[scope].drops.len();
                let name = self.param(inner, lines);
                self.scopes[scope].drops.truncate(before);
                name
            }
            // `|&x|` only wants the number, and the library may well hand over just that instead of its cell.
            PatKind::Ref(inner) if matches!((&inner.kind, self.cx.full(&self.cx.types[p.id])), (PatKind::Bind(_, _, _, None), Ty::Ref(_))) && !self.needs_ref(inner) => {
                let name = self.param(inner, lines);
                lines.push(format!("{} = Rust.deref({})", name, name));
                name
            }
            PatKind::Tuple(items) if self.param_simple(p) => {
                let mut parts = Vec::new();
                let scope = self.scopes.len() - 1;
                let start = self.scopes[scope].drops.len();
                for i in items {
                    parts.push(self.param(i, lines));
                    if matches!(i.kind, PatKind::Wild | PatKind::Bind(_, _, RefKind::Ref | RefKind::Mut, None)) && self.scopes[scope].drops.len() > start {
                        // What nothing was moved out of goes after the variables, in order.
                        let d = self.scopes[scope].drops.pop().unwrap();
                        if parts[parts.len() - 1] == d { self.scopes[scope].drops.insert(start, d) } else { self.scopes[scope].drops.push(d) }
                    }
                }
                format!("({})", parts.join(", "))
            }
            _ => {
                let t = self.temp();
                let mut holder = String::new();
                let own = self.cx.full(&self.cx.types[p.id]);
                self.keep_whole = self.cx.lent.contains(&p.id);
                if self.needs_drop(&own) && !self.keep_whole {
                    self.on_exit(&t, &own);
                }
                if spread(p).len() > 1 {
                    let test = self.test_pat(&t, p);
                    lines.push(test);
                    return t;
                }
                let s = if self.reads_cell(p) { self.sub_pat(p, &mut holder, "0") } else { self.pat(p) };
                lines.push(format!("{} => {}", t, s));
                lines.extend(std::mem::take(&mut self.prologue));
                lines.extend(std::mem::take(&mut self.takes));
                t
            }
        }
    }

    pub(super) fn param_simple(&self, p: &Pat) -> bool {
        match &p.kind {
            PatKind::Bind(_, _, _, None) => !self.needs_ref(p),
            PatKind::Wild => true,
            PatKind::Ref(inner) => !self.reads_cell(p) && self.param_simple(inner),
            PatKind::Tuple(items) => items.len() > 1 && items.iter().all(|i| self.param_simple(i)),
            _ => false,
        }
    }

    // Does this call give a value that nobody else has? What the program's own functions give away they have copied, if need be.
    pub(super) fn is_made(&self, e: &Expr) -> bool {
        let sig = match &e.kind {
            ExprKind::Method(_, _, _, _) => self.cx.res.get(&e.id).map(|r| r.callee.sig),
            ExprKind::Call(f, _) => self.cx.calls.get(&f.id).map(|c| c.sig),
            _ => None,
        };
        // (A clone of an enum may still have its parts in common with the original, see `shares_clones`.)
        sig.is_some_and(|s| self.cx.sigs[s].user && self.cx.sigs[s].has_body) && !matches!(self.own_ty(e), Ty::Ref(_) | Ty::RefMut(_)) && (self.cx.low || self.cx.is_copy(&self.own_ty(e)))
    }

    // Finds the arrays that patterns take apart in a function or a closure, whose variables are in the scopes from the innermost one on.
    // => those of whatever is around it
    pub(super) fn find_cuts(&mut self, body: Body) -> (Vec<Cut>, Vec<Leak>, usize) {
        let mut all = Vec::new();
        let mut leaks = Vec::new();
        let dares = self.dares && self.destructors;
        if self.destructors && self.cx.slices || self.cx.low && self.cx.renews || dares {
            if dares || self.cx.slices {
                let sig = self.cx.sigs[self.def_sig].clone();
                self.cx.promise(&sig);
            }
            let renewed;
            (all, renewed, leaks) = match body {
                Body::Of(f) => self.cx.cuts_in_fn(f, dares),
                Body::Closure(e) => self.cx.cuts_in_closure(e, dares),
            };
            self.cx.given.clear();
            all.retain(|c| self.destructors && self.needs_drop(&self.cx.full(&c.ty)));
            leaks.retain(|c| self.needs_drop(&self.cx.full(&c.ty)));
            for c in leaks.iter_mut().filter(|c| !c.moves.is_empty()) {
                c.moved = self.temp();
            }
            self.whole.extend(renewed.whole);
            self.seen_at.extend(renewed.known);
            if self.cx.low {
                self.empty.extend(renewed.empty);
                self.leaving.extend(renewed.leaving);
                self.behind.extend(renewed.behind);
            }
        }
        let outer = std::mem::replace(&mut self.cut_from, self.scopes.len() - 1);
        (std::mem::replace(&mut self.cuts, all), std::mem::replace(&mut self.unseen, leaks), outer)
    }

    // The variable that a cut is about, and the scope that it ends with. (One from outside of a closure ends with that.)
    fn cut_home(&self, root: usize) -> Option<(String, usize)> {
        if root == 0 {
            return Some((self.self_name.clone(), self.cut_from));
        }
        if let Some(tmp) = self.cut_temps.get(&root) {
            let at = self.scopes.iter().rposition(|s| s.drops.contains(tmp))?;
            return Some((tmp.clone(), at.max(self.cut_from)));
        }
        let at = self.scopes.iter().rposition(|s| s.names.iter().any(|n| n.at == root))?;
        let name = self.scopes[at].names.iter().rfind(|n| n.at == root)?;
        Some((name.ruby.clone(), at.max(self.cut_from)))
    }

    // The way to a part, for the runtime.
    fn way_to(&mut self, steps: &[Step]) -> String {
        let mut path = Vec::new();
        for s in steps {
            if let Some(variant) = s.field.strip_prefix('@') {
                let of = self.cx.full(&s.of);
                path.push(self.ctor_name(&of, variant, false));
            } else if let Some(i) = s.field.strip_prefix('[') {
                path.push(i.trim_end_matches(']').to_string());
            } else if let (Some(i), "tuple") = (s.field.strip_prefix('_'), con_name(&self.cx.full(&s.of)).as_str()) {
                path.push(i.to_string());
            } else {
                path.push(format!(":@{}", ident(&s.field)));
            }
        }
        path.join(", ")
    }

    // `x&.f&.cut_at(1, 3..4)`: from then on, that array goes in pieces.
    pub(super) fn cut_text(&mut self, name: &str, c: &Cut) -> String {
        let path = self.way_to(&c.steps);
        let mut runs: Vec<(usize, usize)> = Vec::new();
        for i in &c.at {
            match runs.last_mut() {
                Some(r) if r.1 + 1 == *i => r.1 = *i,
                _ => runs.push((*i, *i)),
            }
        }
        let runs: Vec<String> = runs.into_iter().map(|(a, b)| if a == b { a.to_string() } else { format!("{}..{}", a, b) }).collect();
        if path.is_empty() { format!("{}&.cut_at({})", name, runs.join(", ")) } else { format!("Rust.cut_part({}, [{}], {})", name, path, runs.join(", ")) }
    }

    // What to do about arrays at the end of the innermost scope, before anything in it is dropped.
    pub(super) fn cuts_here(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        let cuts = std::mem::take(&mut self.cuts);
        for c in &cuts {
            let Some((name, _)) = self.cut_home(c.root).filter(|(_, at)| *at + 1 == self.scopes.len()) else { continue };
            let cut = self.cut_text(&name, c);
            // (A panic could come from anywhere, and all of them go the same way.)
            out.push(match (c.taken, c.flag.as_str()) {
                (true, "") => cut,
                (false, "") => format!("{} if $!", cut),
                (true, flag) => format!("{} if !{} || $!", cut, flag),
                (false, flag) => format!("{} if {} || $!", cut, flag),
            });
        }
        self.cuts = cuts;
        out
    }

    // The parts that rustc takes for empty by then, and so drops nothing of. This goes ahead of the drops, too. (That a panic is why we are here
    // shows in `$!`, if it was not that already.)
    pub(super) fn leaks_here(&mut self, body: &mut String) -> Vec<String> {
        let mut out = Vec::new();
        let mut before = String::new();
        let leaks = std::mem::take(&mut self.unseen);
        for c in &leaks {
            // (What a method drops of itself is called `this`.)
            let Some((name, at)) = self.cut_home(c.root).filter(|(name, at)| *at + 1 == self.scopes.len() && name != "self") else { continue };
            if !c.moved.is_empty() {
                self.scopes[at].places.push(c.moved.clone());
            }
            let leak = format!("{} = Rust.overlook({}, {})", name, name, self.way_to(&c.steps));
            let same = c.flag.is_empty() && c.ends == c.panics;
            if !same && before.is_empty() {
                before = self.temp();
                *body = format!("{} = $!\n{}", before, body);
            }
            let when = match (c.ends, c.panics, c.flag.as_str()) {
                (false, false, "") => String::new(),
                (true, true, "") => {
                    out.push(leak);
                    continue;
                }
                (true, false, "") => format!("$!.equal?({})", before),
                (false, true, "") => format!("!$!.equal?({})", before),
                (ends, panics, flag) => format!("($!.equal?({}) ? {}{} : {})", before, if ends { "!" } else { "" }, flag, panics),
            };
            let when: Vec<&str> = [when.as_str(), c.moved.as_str()].into_iter().filter(|s| !s.is_empty()).collect();
            if !when.is_empty() {
                out.push(format!("{} if {}", leak, when.join(" || ")));
            }
        }
        self.unseen = leaks;
        out
    }

    // The same for what an assignment drops: the ways to them from there.
    pub(super) fn leaks_before(&mut self, target: &Expr) -> Vec<Lost> {
        let mut out = Vec::new();
        let leaks = std::mem::take(&mut self.unseen);
        for c in &leaks {
            for a in c.assigned.iter().filter(|a| a.id == target.id) {
                out.push(Lost { way: self.way_to(&c.steps[a.depth..]), always: a.left, moved: c.moved.clone() });
            }
        }
        self.unseen = leaks;
        out
    }

    // A part is moved out in the expression, pattern or closure with this id: what to note about that while running, if it is one of `root`.
    pub(super) fn moves_at(&self, id: usize, root: Option<usize>) -> Vec<String> {
        self.unseen.iter().filter(|c| c.moves.contains(&id) && root.is_none_or(|r| r == c.root)).map(|c| format!("{} = true", c.moved)).collect()
    }

    // This way out, `return` or the like, is one of those that take arrays along in pieces, while the end of the block does not, or the other way
    // around: makes a note of that while running, in front of the value `v`.
    pub(super) fn way_out(&mut self, id: usize, v: &str) -> String {
        let mut notes = String::new();
        let mut cuts = std::mem::take(&mut self.cuts);
        for c in cuts.iter_mut().filter(|c| c.others.contains(&id)) {
            let Some((_, at)) = self.cut_home(c.root) else { continue };
            notes.push_str(&self.note_way(&mut c.flag, at));
        }
        self.cuts = cuts;
        let mut leaks = std::mem::take(&mut self.unseen);
        for c in leaks.iter_mut().filter(|c| c.others.contains(&id)) {
            let Some((_, at)) = self.cut_home(c.root) else { continue };
            notes.push_str(&self.note_way(&mut c.flag, at));
        }
        self.unseen = leaks;
        if notes.is_empty() { v.to_string() } else { format!("({}{})", notes, or_nil(v.to_string())) }
    }

    fn note_way(&mut self, flag: &mut String, at: usize) -> String {
        if flag.is_empty() {
            *flag = self.temp();
        }
        if !self.scopes[at].places.contains(flag) {
            self.scopes[at].places.push(flag.clone());
        }
        format!("{} = true; ", flag)
    }

    // Before `target` gets something else, it may be in pieces.
    pub(super) fn cuts_before(&mut self, target: &Expr) -> String {
        let cuts = std::mem::take(&mut self.cuts);
        let mut out = String::new();
        for c in cuts.iter().filter(|c| c.assigned.contains(&target.id)) {
            if let Some((name, _)) = self.cut_home(c.root) {
                out.push_str(&format!("{}; ", self.cut_text(&name, c)));
            }
        }
        self.cuts = cuts;
        out
    }

    pub(super) fn if_expr(&mut self, e: &Expr, word: &str) -> String {
        if let ExprKind::If(c, then, els) = &e.kind {
            self.scopes.push(Scope::default());
            let outer = self.quiet;
            if has_let(c) {
                self.listen(e);
            }
            let mark = self.temps.len();
            if let ExprKind::Let(p, _) = &c.kind {
                self.note_read(p, &[&|f: &mut dyn FnMut(&Expr)| walk_block(then, f)]);
            }
            let cond = self.cond(c);
            let cond = if let ExprKind::Let(p, _) = &c.kind { self.opened(cond, p) } else { cond };
            let known = self.mark();
            self.learn(c, e);
            let body = self.block_body(then);
            self.back_to(known);
            let known = self.mark();
            self.learn_not(c, e);
            // The pattern's variables belong to the branch, but what it looked at does not. Since 2024
            // that goes before an `else`.
            let rescoped = self.cx.edition(e.id) >= 2024;
            self.raise_temps(c, rescoped);
            let before = if rescoped { self.drop_condition(c, mark, 0) } else { Vec::new() };
            let body = self.close_scope(body, false);
            self.quiet = outer;
            let mut out = format!("{} {}\n{}", word, cond, indent(&body));
            if els.is_none() && !before.is_empty() {
                out.push_str(&format!("\nelse\n{}", indent(&or_nil(before.join("\n")))));
            }
            if let Some(b) = els {
                if !before.is_empty() {
                    let other = self.body_of(b);
                    out.push_str(&format!("\nelse\n{}\n{}", indent(&before.join("\n")), indent(&or_nil(other))));
                } else if let ExprKind::If(_, _, _) = &b.kind {
                    out.push_str(&format!("\n{}", self.if_expr(b, "elsif")));
                } else {
                    let other = self.body_of(b);
                    out.push_str(&format!("\nelse\n{}", indent(&or_nil(other))));
                }
            }
            self.back_to(known);
            return out;
        }
        String::new()
    }

    // `match r { Some(_) => .., other => *other = None }`: with `r` a `&mut` to something Ruby cannot
    // change in place, `other` is the cell while the patterns look at what is in it.
    pub(super) fn binds_cell(&self, p: &Pat) -> bool {
        match (&p.kind, self.cx.full(&self.cx.types[p.id])) {
            (PatKind::Bind(_, _, RefKind::Move | RefKind::Mut, _), Ty::RefMut(t)) => self.kind(&t) == Kind::Value,
            _ => false,
        }
    }

    // What to look at, and the cell it is in.
    // `let Bar(x): &mut Bar = foo;`, where foo is something that derefs to a Bar.
    fn is_led_on(&self, e: &Expr) -> bool {
        let Some(want) = self.cx.expect.get(&e.id) else { return false };
        let (want, have) = (self.cx.own(want), self.own_ty(e));
        if !matches!((&want, &have), (Ty::Ref(_), Ty::Ref(_) | Ty::RefMut(_)) | (Ty::RefMut(_), Ty::RefMut(_))) {
            return false;
        }
        if self.cx.holds_boxes && leads_to_held(&have) && !leads_to_held(&want) {
            return true; // out of a Box that is kept as one
        }
        let (want, have) = (strip(&want), strip(&have));
        let name = con_name(&want);
        self.cx.is_user(&name) && !is_dyn(&want) && name != con_name(&have) && self.cx.deref_step(&have).is_some()
    }

    pub(super) fn subject_cell(&mut self, e: &Expr) -> (String, String) {
        let cell = match &e.kind {
            _ if self.is_led_on(e) => self.coerced(e),
            ExprKind::Ref(true, inner) => self.mutref(inner),
            _ if !matches!(self.own_ty(e), Ty::RefMut(_)) => self.mutref(e), // `ref mut x`
            _ => self.expr(e),
        };
        // What a pattern takes out of something that was only made for this is gone from there.
        self.keep_whole = matches!(self.own_ty(e), Ty::Ref(_) | Ty::RefMut(_)) || { let t = self.own_ty(e); !self.needs_drop(&t) };
        if is_word(&cell) {
            return (format!("{}.v", cell), cell);
        }
        // A field of something: only who binds it needs a reference to it.
        let place = if let ExprKind::Ref(true, inner) = &e.kind { inner } else { e };
        if matches!(&place.kind, ExprKind::Field(_, _)) && !matches!(self.own_ty(place), Ty::Ref(_) | Ty::RefMut(_)) && self.repeatable(place) && self.is_place(place) {
            let keep = self.keep_whole;
            let v = self.rv(place);
            self.keep_whole = keep;
            return (v, cell);
        }
        let tmp = self.temp();
        (format!("({} = {}).v", tmp, cell), tmp)
    }

    pub(super) fn peel_cell(&mut self, p: &Pat, cell: &str) -> Pat {
        match &p.kind {
            PatKind::Bind(name, _, _, sub) if !cell.is_empty() && self.binds_cell(p) => {
                let ruby = self.declare(name, false, p.id);
                self.prologue.push(format!("{} = {}", ruby, cell));
                sub.as_ref().map(|s| (**s).clone()).unwrap_or(Pat { id: 0, line: p.line, kind: PatKind::Wild })
            }
            _ => p.clone(),
        }
    }

    // `whole @ Some(_)` has all of `e`, which was written as `v`: that has to be empty then.
    pub(super) fn takes_whole(&mut self, e: &Expr, v: &str, pat: &Pat) {
        let mut p = pat;
        while let PatKind::Or(all) = &p.kind {
            p = &all[0];
        }
        if self.keep_whole || !matches!(p.kind, PatKind::Bind(_, _, RefKind::Move, Some(_))) {
            return;
        }
        let made = v.strip_prefix('(').and_then(|v| v.split_once(" = ")).map(|(n, _)| n.to_string()).filter(|n| self.temps.contains(n));
        let gone = match &e.kind {
            _ if made.is_some() => format!("{} = nil", made.unwrap()),
            ExprKind::Path(_) => format!("{} = nil", self.expr(e)),
            _ if self.is_place(e) => self.move_out(e),
            _ => return,
        };
        self.takes.push(gone);
    }

    // What a match or `if let` looks at. `&mut place` needs no cell just to be taken apart.
    pub(super) fn subject(&mut self, e: &Expr, pat: &Pat) -> String {
        let (s, keep) = self.looked_at(e, pat);
        self.keep_whole = keep; // a closure in it may have had matches of its own
        s
    }

    pub(super) fn looked_at(&mut self, e: &Expr, pat: &Pat) -> (String, bool) {
        if self.is_led_on(e) {
            let to = self.cx.own(&self.cx.expect[&e.id]);
            let s = self.coerced(e);
            return (self.step(s, &to), true);
        }
        if let ExprKind::Ref(is_mut, inner) = &e.kind {
            if *is_mut {
                self.mark_written(inner);
            }
            let part = matches!(&inner.kind, ExprKind::Index(_, i) if cuts(&self.ty(i)));
            let keep = self.keep_whole;
            return (if *is_mut && part { self.mutref(inner) } else if is_held(&self.own_ty(inner)) { self.hold(inner) } else { self.rv(inner) }, keep);
        }
        let t = self.own_ty(e);
        let keep = !self.needs_drop(&t);
        self.keep_whole = keep;
        if let (PatKind::Bind(_, _, RefKind::Move, None), true, false) = (&pat.kind, self.chained, keep) {
            // It only stays with the variable if all that follows holds as well.
            let s = if self.is_place(e) { self.move_out(e) } else { self.expr(e) };
            let tmp = self.temp();
            self.temps.push(tmp.clone());
            self.on_exit(&tmp, &t);
            self.takes.push(format!("{} = nil", tmp));
            return (format!("({} = {})", tmp, s), keep);
        }
        if !keep && !self.is_place(e) && !self.chained {
            // `while let Some(x) = stack.pop()`: the pattern takes everything there is to take.
            if let (PatKind::TupleStruct(segs, items), "Option") = (&pat.kind, con_name(&t).as_str()) {
                if let (Some(PatKind::Bind(_, _, RefKind::Move, None)), "Some") = (items.first().map(|i| i.kind.clone()), segs[segs.len() - 1].as_str()) {
                    return (self.expr(e), true);
                }
            }
            if let PatKind::Bind(_, _, RefKind::Move, None) = &pat.kind {
                return (self.expr(e), true);
            }
        }
        if let (PatKind::Bind(_, _, RefKind::Move, None), true, false) = (&pat.kind, self.is_place(e), keep) {
            return (self.move_out(e), keep);
        }
        (if is_held(&t) { self.hold(e) } else { self.rv(e) }, keep) // no pattern looks into a Box
    }

    // `match list.pop() { Some(x) => .., None => .. }`
    pub(super) fn as_if_let(&mut self, e: &Expr, subject: &Expr, arms: &Vec<Arm>) -> Option<Expr> {
        if arms.len() != 2 || arms.iter().any(|a| a.guard.is_some()) || !self.may_be_nil(subject) || self.needs_drop(&self.own_ty(subject)) {
            return None;
        }
        let some = |p: &Pat| matches!(&p.kind, PatKind::TupleStruct(segs, items) if segs[segs.len() - 1] == "Some" && matches!(items.as_slice(), [Pat { kind: PatKind::Bind(_, _, RefKind::Move, None), .. }]));
        let none = |p: &Pat| matches!(&p.kind, PatKind::Wild) || matches!(&p.kind, PatKind::Path(p) if p.segs[p.segs.len() - 1] == "None");
        let (a, b) = if some(&arms[0].pat) && none(&arms[1].pat) { (&arms[0], &arms[1]) } else if none(&arms[0].pat) && !matches!(arms[0].pat.kind, PatKind::Wild) && some(&arms[1].pat) { (&arms[1], &arms[0]) } else { return None };
        let test = Expr { id: subject.id, line: subject.line, kind: ExprKind::Let(a.pat.clone(), Box::new(subject.clone())) };
        let then = Block { stmts: Vec::new(), tail: Some(Box::new(a.body.clone())) };
        Some(Expr { id: e.id, line: e.line, kind: ExprKind::If(Box::new(test), then, Some(Box::new(b.body.clone()))) })
    }

    pub(super) fn match_expr(&mut self, subject: &Expr, arms: &Vec<Arm>) -> String {
        if arms.iter().any(|a| self.binds_mut(&a.pat)) {
            self.mark_written(subject);
        }
        let blank = Pat { id: 0, line: subject.line, kind: PatKind::Wild };
        let (first, cell) = if arms.iter().any(|a| spread(&a.pat).iter().any(|p| self.binds_cell(p))) {
            self.subject_cell(subject)
        } else {
            (self.subject(subject, &blank), String::new())
        };
        let keep = self.keep_whole;
        // `match (a, b)`: if no pattern keeps the tuple, it need not be one.
        let apart = matches!(&subject.kind, ExprKind::Tuple(_)) && first.starts_with("Tuple[") && !self.cx.low;
        let first = if apart && arms.iter().flat_map(|a| spread(&a.pat)).all(|p| matches!(p.kind, PatKind::Tuple(_) | PatKind::Wild)) {
            first["Tuple".len()..].to_string()
        } else {
            first
        };
        if arms.is_empty() {
            return "nil".to_string();
        }
        // Where the fields of what is looked at can be read: a variable, or a temporary if a pattern may take its name.
        let mut place = first.clone();
        let named = !is_word(first.strip_prefix('@').unwrap_or(&first)) || arms.iter().any(|a| binds_stem(&a.pat, &first));
        if named && arms.iter().any(|a| has_binds(&a.pat) && either(&a.pat).into_iter().any(|p| self.has_readers(p))) {
            place = self.temp();
        }
        let named = named && place == first;
        let mut done: Vec<(String, String)> = Vec::new();
        let dispatched = self.dispatched(arms);
        let outer = self.quiet;
        for a in arms {
            // Each alternative that fits asks the guard again.
            let every = if a.guard.as_ref().is_some_and(|g| !self.repeatable(g)) { spread_in(&a.pat, true, true) } else { Vec::new() };
            let alts = if every.len() > 1 && may_overlap(&every) { every } else { spread(&a.pat) };
            for p in &alts {
                self.scopes.push(Scope::default());
                self.note_read(p, &[&|f: &mut dyn FnMut(&Expr)| a.guard.iter().for_each(|g| walk(g, f)), &|f: &mut dyn FnMut(&Expr)| walk(&a.body, f)]);
                let same = self.same_names;
                let trying = std::mem::replace(&mut self.trying, true);
                if alts.len() > 1 && self.any_drop {
                    // Whichever alternative it is, variables are dropped in the order the first one names them in.
                    let taken = self.takes.len();
                    walk_binds(&alts[0], &mut |b, name| { self.declare_pat(b, name, false); });
                    self.takes.truncate(taken);
                    self.same_names = true;
                }
                self.keep_whole = keep;
                let mut opened = String::new();
                let p = self.peel_cell(p, &cell);
                let mut whole = &p;
                while let PatKind::Ref(inner) = &whole.kind {
                    whole = inner;
                }
                let mut head = match &whole.kind {
                    PatKind::Wild if a.guard.is_none() => "else".to_string(),
                    _ => {
                        let mut from = None;
                        if let (PatKind::Bind(_, _, RefKind::Move, _), false) = (&whole.kind, keep || !self.is_place(subject)) {
                            // Before the pattern brings in a variable of the same name.
                            from = Some(if let ExprKind::Path(_) = &subject.kind { format!("{} = nil", self.expr(subject)) } else { self.move_out(subject) });
                        }
                        // Nor does the temporary it was in still have it.
                        let tmp = first.strip_prefix('(').and_then(|f| f.split_once(" = ")).map(|f| f.0.to_string()).filter(|n| self.temps.contains(n));
                        if let (PatKind::Bind(_, _, RefKind::Move, _), false, Some(tmp)) = (&whole.kind, keep || self.is_place(subject), tmp) {
                            from = Some(format!("{} = nil", tmp));
                        }
                        let s = if dispatched { either(&p).iter().map(|x| {
                            let known = self.as_literal(x);
                            self.pat(known.as_ref().unwrap_or(x))
                        }).collect::<Vec<_>>().join(", ") } else {
                            self.looked_in = if named { String::new() } else { place.clone() };
                            self.fresh = self.is_made(subject);
                            let s = self.pat(&p);
                            self.fresh = false;
                            self.looked_in.clear();
                            s
                        };
                        self.takes.extend(from);
                        let s = match (!named && self.has_readers(whole)).then(|| plain_fields(&s)).flatten() {
                            Some((class, names, _)) if names.is_empty() => class,
                            Some((class, names, fields)) => {
                                let from = fields.iter().map(|f| format!("{}.{}", place, f)).collect::<Vec<_>>().join(", ");
                                opened = format!("{} = {}", names.join(", "), from);
                                class
                            }
                            None => s,
                        };
                        format!("{} {}", if dispatched { "when" } else { "in" }, if s.starts_with("[") && s.ends_with("]") && s != "[]" || s.ends_with("..)") { s } else { strip_parens(&s) })
                    }
                };
                self.same_names = same;
                self.trying = trying;
                let mut takes = std::mem::take(&mut self.takes);
                let mut kept = Vec::new();
                if a.guard.is_none() && !opened.is_empty() {
                    self.prologue.insert(0, std::mem::take(&mut opened));
                }
                if let Some(g) = &a.guard {
                    let mark = self.temps.len();
                    let mut lead = self.prologue.join("; ");
                    let depth = self.scopes.len() - 1;
                    let owned = self.scopes[depth].drops.len();
                    let mut cond = self.cond(g);
                    let own = self.scopes[depth].drops[owned..].to_vec();
                    if has_let(g) {
                        // What `if let` made stays for the arm, unless there is none.
                        let drops = self.drop_condition(g, mark, owned);
                        if !drops.is_empty() {
                            cond = format!("({} || ({}; false))", atom(&cond), drops.join("; "));
                        }
                    } else if !own.is_empty() {
                        let drops = self.drop_names(&own.into_iter().rev().collect()).join("; ");
                        cond = format!("begin {} ensure {} end", cond, drops);
                    }
                    takes.append(&mut self.takes);
                    // `ref z` is one variable, for the guard and for the arm.
                    walk_binds(&a.pat, &mut |b, _| {
                        let by_ref = matches!(b.kind, PatKind::Bind(_, _, RefKind::Ref | RefKind::Mut, _)) || self.cx.ref_binds.contains_key(&b.id);
                        let scope = &self.scopes[depth];
                        let its = |at: &&String| scope.names.iter().any(|n| n.at == b.id && at.strip_suffix("_at") == Some(n.ruby.as_str()));
                        kept.extend(scope.places.iter().filter(|_| by_ref).filter(its).cloned());
                    });
                    if !kept.is_empty() {
                        lead.insert_str(0, &format!("{} = nil; ", kept.join(" = ")));
                        lead.truncate(lead.trim_end_matches("; ").len());
                    }
                    let one = opened.split_once(" = ").map(|(name, _)| format!("{}.", name)).filter(|n| lead.is_empty() && cond.starts_with(n.as_str()));
                    if let Some(name) = one {
                        head = format!("{} if ({}){}", head, opened, &cond[name.len() - 1..]);
                    } else if !lead.is_empty() || !opened.is_empty() {
                        let lead = [opened, lead].into_iter().filter(|l| !l.is_empty()).map(|l| l + "; ").collect::<String>();
                        head = format!("{} if ({}{})", head, lead, cond);
                    } else {
                        head = format!("{} if {}", head, cond);
                    }
                }
                self.takes = takes;
                let body = self.body_of(&a.body);
                let last = self.scopes.len() - 1;
                self.scopes[last].places.retain(|at| !kept.contains(at));
                let body = or_nil(self.close_scope(body, false));
                let last = head == "else";
                if last {
                    self.quiet = outer;
                    if done.is_empty() {
                        // Ruby has no `case` without an `in`.
                        let subject = first;
                        return if is_word(&subject) && !body.contains('\n') { body } else if is_word(&subject) {
                            format!("begin\n{}\nend", indent(&body)) // (more than one line, and somebody may want what comes out)
                        } else { format!("begin\n{}\nend", indent(&format!("{}\n{}", subject, body))) };
                    }
                }
                done.push((head, body));
                if last {
                    return case_text(&if place == first { first } else { format!("{} = {}", place, first) }, done, self.cx.low);
                }
            }
        }
        self.quiet = outer;
        case_text(&if place == first { first } else { format!("{} = {}", place, first) }, done, self.cx.low)
    }

    // The same for `(x in Some[y])`: only which class it is, and `y = x._0` comes first in what is done then.
    pub(super) fn opened(&mut self, test: String, p: &Pat) -> String {
        if !self.has_readers(p) {
            return test;
        }
        let parts = test.strip_prefix('(').and_then(|t| t.strip_suffix(')')).and_then(|t| t.rsplit_once(" in ")).map(|(v, s)| (v.to_string(), plain_fields(s)));
        let Some((v, Some((class, names, fields)))) = parts else { return test };
        if names.is_empty() {
            return format!("({} in {})", v, class);
        }
        let (place, v) = if let Some(place) = place_of(&v) { (place, v) } else {
            let tmp = self.temp();
            (tmp.clone(), format!("({} = {})", tmp, strip_parens(&v)))
        };
        let from = fields.iter().map(|f| format!("{}.{}", place, f)).collect::<Vec<_>>().join(", ");
        self.prologue.insert(0, format!("{} = {}", names.join(", "), from));
        format!("({} in {})", v, class)
    }

    // Notes which variables of a pattern are only ever looked at in there: `n == "a"`, `n.len()`, `f(&n)`. Who has moved such a part
    // out of something cloned need not copy it.
    fn note_read(&mut self, p: &Pat, within: &[&dyn Fn(&mut dyn FnMut(&Expr))]) {
        let mut names: Vec<(usize, String, i32)> = Vec::new();
        walk_binds(p, &mut |b, name| {
            let t = self.cx.shallow(&self.cx.types[b.id]);
            if !self.cx.ref_binds.contains_key(&b.id) && !matches!(t, Ty::Ref(_) | Ty::RefMut(_)) && !self.cx.is_copy(&t) {
                names.push((b.id, name.to_string(), 0));
            }
        });
        if names.is_empty() || self.cx.low {
            return;
        }
        for all in within {
            all(&mut |x| {
                if let Some(name) = plain_name(x) {
                    names.iter_mut().filter(|n| n.1 == name).for_each(|n| n.2 += 1);
                }
                // (`v[0] += 1` only reads the v, and yet it is not what it was.)
                self.changed_in(x, &mut |name| names.iter_mut().filter(|n| n.1 == name).for_each(|n| n.2 += 1));
                let read: Vec<&Expr> = match &x.kind {
                    ExprKind::Ref(false, a) => vec![a],
                    ExprKind::Binary(_, a, b) if is_comparison(x) => vec![a, b],
                    ExprKind::Format(pieces) => pieces.iter().filter_map(|p| p.arg.as_ref()).collect(),
                    ExprKind::Index(a, _) | ExprKind::Field(a, _) if self.cx.is_copy(&self.own_ty(x)) => vec![a],
                    ExprKind::Method(a, _, _, _) if self.cx.res.get(&x.id).is_some_and(|r| self.cx.sigs[r.callee.sig].self_kind == SelfKind::Shared) => vec![a],
                    _ => Vec::new(),
                };
                for name in read.into_iter().filter_map(plain_name) {
                    names.iter_mut().filter(|n| n.1 == name).for_each(|n| n.2 -= 1);
                }
            });
        }
        self.only_read.extend(names.into_iter().filter(|n| n.2 == 0).map(|n| n.0));
    }

    // What the pattern names can be asked for its fields, `x._0`.
    fn has_readers(&mut self, p: &Pat) -> bool {
        if let PatKind::Ref(inner) = &p.kind {
            return self.has_readers(inner);
        }
        let PatKind::TupleStruct(segs, _) = &p.kind else { return false };
        self.cx.ctor(segs).is_some_and(|c| {
            let name = con_name(&c.ty);
            name == "Option" || name == "Result" || self.cx.is_user(&name)
        })
    }

    // Is this a choice between plain values? Ruby finds the right `when "a", "b"` by a single look into a table,
    // but tries one `in "a" | "b"` after the other.
    // `const HELD: &str = "held";` as a pattern. Ruby jumps to the right `when` only if all of them are literals.
    fn as_literal(&self, p: &Pat) -> Option<Pat> {
        let PatKind::Path(path) = &p.kind else { return None };
        if path.canon.len() > 1 || path.owner.is_some() {
            return None;
        }
        let e = self.cx.const_vals.get(&path.canon[0])?;
        let plain = matches!(&e.kind, ExprKind::Str(_) | ExprKind::Int(_, _) | ExprKind::Char(_));
        if plain { Some(Pat { id: p.id, line: p.line, kind: PatKind::Lit(Box::new(Expr { id: p.id, line: p.line, kind: e.kind.clone() })) }) } else { None }
    }

    pub(super) fn dispatched(&self, arms: &Vec<Arm>) -> bool {
        let mut values = 0;
        for (i, a) in arms.iter().enumerate() {
            if a.guard.is_some() {
                return false;
            }
            if let PatKind::Wild = &a.pat.kind {
                return i == arms.len() - 1 && values > 2;
            }
            for p in either(&a.pat) {
                let known = self.as_literal(p);
                let PatKind::Lit(e) = &known.as_ref().unwrap_or(p).kind else { return false };
                let plain = match &e.kind {
                    ExprKind::Int(_, _) => is_int(&con_name(&self.ty(e))),
                    ExprKind::Str(_) => con_name(&self.ty(e)) == "str",
                    ExprKind::Char(_) => true,
                    _ => false,
                };
                if !plain {
                    return false;
                }
                values += 1;
            }
        }
        false
    }
}
