// Where panics come from. Nothing in the generated code says so: the program ends with one line
// that maps positions in the Ruby to positions in the Rust, and the runtime looks a panic up there
// only when there is one (`Rust.places` and what follows it in runtime/rust.rb).
//
// While code is still text, a marker sits in front of every call that may panic: `x^.unwrap`,
// `(a + b)^.i32`. That is MARK and one or two characters for the number of the site. `Gen::strip`
// takes them all out again, once the text is final. A marker is never the first or the last thing
// in an expression (except before `raise`), so looking at how some text starts or ends still works;
// comparing whole texts does not.
use std::collections::HashMap;
use std::rc::Rc;

use crate::ast::*;
use crate::codegen::{Gen, behind};
use crate::names::*;
use crate::infer::*;
use crate::library::is_lib_line;
use crate::widths::column_after;
use crate::unicode::in_name;

pub const MARK: char = '\u{10FFFD}';
// No text of the program's own may contain one of these: see names::escape.
pub const FIRST_MARK: char = '\u{F0000}';
const BASE: usize = 0x10000;

// Where the integer types get their methods; what overflows in there says so.
const INTS: &[(&str, usize)] = &[
    ("i8", 387), ("i16", 412), ("i32", 437), ("i64", 462), ("i128", 487), ("isize", 567),
    ("u8", 594), ("u16", 1243), ("u32", 1299), ("u64", 1331), ("u128", 1363), ("usize", 1461),
];

// Std's methods that never panic themselves, so that the common ones need no entry.
const QUIET: &[&str] = &[
    "all", "any", "as_bytes", "as_deref", "as_mut", "as_ref", "as_slice", "as_str", "borrowed", "bytes", "chain", "char_indices", "chars", "clear", "contains", "contains_key",
    "copied", "ends_with", "entry", "enumerate", "extend", "filter", "filter_map", "find", "first", "flat_map", "flatten", "fold", "for_each", "get", "get_mut", "into_iter", "is_empty",
    "is_err", "is_none", "is_ok", "is_some", "iter", "iter_mut", "keys", "len", "lines", "map", "map_err", "max", "min", "next", "ok", "or_insert", "or_insert_with", "parse", "peek",
    "peekable", "pop", "position", "push", "push_str", "rev", "skip", "skip_while", "split_whitespace", "starts_with", "take", "take_while", "trim", "unwrap_or", "unwrap_or_default",
    "unwrap_or_else", "values", "zip",
];

// A place in the Rust, and what to know about it:
//   ,  nothing          ^  the start of a #[track_caller] function, or one of std's own
//   @  the call goes through a pointer or a trait object, so a #[track_caller] function there names itself
//   >  the function in a variable that this is; whoever calls that is meant
//   ~  a future, which says so if it is asked again after it was done
//   :  the start of a function of the program's, whose name comes after the place; ( if it is #[track_caller]
//   |  the start of a closure in there, and which one it is
//   <  a panic that goes to std's `begin_panic`, which a backtrace shows
//   =  an assert without a message; what it asserts comes after the place
//   others: the arithmetic done there, which Ruby's own error does not mention (`!` negates, `&` is pow)
type Site = (usize, usize, char, usize); // the last: 1 + index into `texts` or `names`, or 0

#[derive(Default)]
pub struct Sites {
    list: Vec<Site>, // line, column, kind; or 0, 1 + index into `outside`, kind; or 0, 0, kind in std's own code
    numbers: HashMap<Site, usize>,
    texts: Vec<String>, // of asserts
    names: Vec<String>, // of functions and closures, for backtraces
    named: HashMap<usize, String>, // the marker of a function, by its signature
    closures: HashMap<usize, String>, // and of a closure, by the expression
    numbered: HashMap<String, usize>, // which of `names` that is
    outside: Vec<String>, // places in the real std, as file:line:column
    pub here: String, // the marker for the expression being generated, or ""
    planted: bool,
    hides: bool, // one of the list has the kind '@'
    by_type: Vec<usize>, // those of the list that would be another place for another type
}

impl Sites {
    fn number(&mut self, site: Site) -> usize {
        if let Some(n) = self.numbers.get(&site) {
            return *n;
        }
        self.hides = self.hides || site.0 > 0 && site.2 == '@';
        self.list.push(site);
        self.numbers.insert(site, self.list.len() - 1);
        self.list.len() - 1
    }

    // Code that the compiler made up has no line, like std's.
    pub fn mark(&mut self, line: usize, col: usize, kind: char) -> String {
        self.marker((line, if line == 0 { 0 } else { col }, kind, 0))
    }

    fn marker(&mut self, site: Site) -> String {
        let n = self.number(site);
        let mut out = MARK.to_string();
        if n >= BASE {
            out.push(char::from_u32(0x100000 + (n / BASE) as u32).unwrap());
        }
        out.push(char::from_u32(0xF0000 + (n % BASE) as u32).unwrap());
        out
    }

    fn text(&mut self, s: &str) -> usize {
        if let Some(k) = self.texts.iter().position(|t| t == s) {
            return k + 1;
        }
        self.texts.push(s.to_string());
        self.texts.len()
    }

    pub fn closure_mark(&mut self, name: &str, line: usize, col: usize) -> String {
        let k = match self.numbered.get(name) {
            Some(k) => *k,
            None => {
                self.names.push(name.to_string());
                self.numbered.insert(name.to_string(), self.names.len());
                self.names.len()
            }
        };
        self.marker((line, col, '|', k))
    }

    // In the real std, for what is not #[track_caller] there.
    pub fn mark_std(&mut self, place: &str, kind: char, said: usize) -> String {
        let k = match self.outside.iter().position(|p| p == place) {
            Some(k) => k,
            None => {
                self.outside.push(place.to_string());
                self.outside.len() - 1
            }
        };
        self.marker((0, k + 1, kind, said))
    }

    // Marks the calls in `s` with the current marker, unless that has been done.
    pub fn finish(&mut self, s: String) -> String {
        if self.here.is_empty() || self.planted { s } else { mark_calls(&s, &self.here) }
    }

    // The place in std where a clone of that type finds a RefCell in use: see `clone_place`.
    pub fn mark_clone(&mut self, place: &str) -> String {
        let mark = self.mark_std(place, ',', 0);
        let n = site_number(&mark[MARK.len_utf8()..]);
        if !self.by_type.contains(&n) {
            self.by_type.push(n);
        }
        mark
    }

    // Marks the calls in `s`, which are for something that rustc or its library does here.
    pub fn at_place(&mut self, s: &str, site: String) -> String {
        mark_calls(s, &site)
    }

    // The marker, for whoever writes the call itself.
    pub fn plant(&mut self) -> String {
        self.planted = true;
        self.here.clone()
    }
}

// Where a RefCell that somebody is changing says no to a clone of this: `Some("")` is whoever called for that, and else it is the line in
// std that clones what is in there. None if there is no RefCell, or only behind an Rc or in a type of the program's.
pub fn clone_place(t: &Ty) -> Option<&'static str> {
    let Ty::Con(n, args) = t else { return None };
    let place = match n.as_str() {
        "RefCell" => return Some(""),
        "Vec" | "BinaryHeap" => "alloc/src/slice.rs:432:38",
        "Option" => "core/src/option.rs:2280:31",
        "Box" if args.first().is_some_and(is_slice) => return clone_place(&args[0]),
        "Box" => "core/src/clone/uninit.rs:20:33",
        "Array" => "core/src/array/mod.rs:486:21",
        "tuple" | "HashMap" => "core/src/clone.rs:236:5",
        "BTreeMap" => "alloc/src/collections/btree/map.rs:264:56",
        "Result" if clone_place(&args[0]).is_some() => "core/src/result.rs:1908:27",
        "Result" => "core/src/result.rs:1909:29",
        "VecDeque" | "LinkedList" => "core/src/ops/function.rs:166:5",
        "OnceLock" => "core/src/ops/function.rs:250:5",
        "OnceCell" => "core/src/cell/once.rs:406:49",
        "ManuallyDrop" => "core/src/mem/manually_drop.rs:153:16",
        "Reverse" => "core/src/cmp.rs:740:24",
        "Range" => "core/src/ops/range.rs:84:16",
        "Bound" => "core/src/ops/range.rs:709:16",
        "ControlFlow" => "core/src/ops/control_flow.rs:88:16",
        "Poll" => "core/src/task/poll.rs:10:16",
        "Cow" => "alloc/src/borrow.rs:78:14",
        _ => return None,
    };
    args.iter().rev().find_map(clone_place).map(|inner| if inner.is_empty() { place } else { inner })
}

// `#[at($name)]` in the macro that writes the operators of these.
pub fn own_place(at: &str) -> &str {
    match at {
        "Wrapping" => "core/src/num/wrapping.rs:566:1",
        "Saturating" => "core/src/num/saturating.rs:555:1",
        _ => at,
    }
}

// The runtime knows where std is; other crates that it is made of come with their whole path.
fn std_file(place: &str) -> String {
    let file = place.split(':').next().unwrap();
    if file.starts_with('/') { file.to_string() } else { format!("<{}", file) }
}

// Where `align_offset` complains, which every kind of pointer has for itself.
fn aligner(of: &Ty) -> &'static str {
    match of {
        Ty::Con(n, args) if n == "*ptr" => {
            finer(NAMED);
            if con_name(&args[1]) == "mut" { "core/src/ptr/mut_ptr.rs:1590:13" } else { "core/src/ptr/const_ptr.rs:1306:13" }
        }
        _ => "core/src/ptr/non_null.rs:1285:13",
    }
}

// What the methods of integers were doing when they overflowed.
fn overflow_in(name: &str) -> Option<char> {
    let plain = name.trim_start_matches("strict_").trim_start_matches("unchecked_").trim_end_matches("_unsigned").trim_end_matches("_signed");
    Some(match plain {
        "add" => '+',
        "sub" => '-',
        "mul" => '*',
        "div" | "div_euclid" => '/',
        "neg" | "abs" => '!',
        "pow" => '&',
        _ => return None,
    })
}

// Does a call start at `i`? `.name` (or a number that will be a name), `x[..]`, and the operators
// that can fail by themselves.
pub fn call_at(t: &Vec<char>, i: usize) -> bool {
    let after = if i + 1 < t.len() { t[i + 1] } else { ' ' };
    let before = if i > 0 { t[i - 1] } else { ' ' };
    match t[i] {
        '.' => (after.is_ascii_lowercase() || after == '$' || after == '\u{1}') && before != '.' && before != ' ',
        '[' => in_name(before) || [')', ']', '}'].contains(&before),
        ' ' => (after == '/' || after == '%') && i + 2 < t.len() && t[i + 2] == ' ',
        _ => false,
    }
}

// The text without its markers.
pub fn plain(s: &str) -> String {
    if !s.contains(MARK) {
        return s.to_string();
    }
    let mut out = String::new();
    for (k, piece) in s.split(MARK).enumerate() {
        out.push_str(if k == 0 { piece } else { piece.trim_start_matches(|c| c >= FIRST_MARK) });
    }
    out
}

// What a marker, without its MARK, says.
fn site_number(mark: &str) -> usize {
    mark.chars().fold(0, |n, c| if c as usize >= 0x100000 { (c as usize - 0x100000) * BASE } else { n + c as usize - 0xF0000 })
}

impl Sites {
    // The same, for telling versions of a function apart: whether a call goes through a trait object that hides
    // a #[track_caller] is a difference, and so is where in std something is cloned.
    pub fn told_apart(&self, s: &str) -> String {
        if !self.hides && self.by_type.is_empty() {
            return plain(s);
        }
        let mut out = String::new();
        for (k, piece) in s.split(MARK).enumerate() {
            let rest = if k == 0 { piece } else { piece.trim_start_matches(|c| c >= FIRST_MARK) };
            let n = site_number(&piece[..piece.len() - rest.len()]);
            if k > 0 && self.list[n].0 > 0 && self.list[n].2 == '@' {
                out.push('@');
            }
            if k > 0 && self.by_type.contains(&n) {
                out.push_str(&format!("@{}", n));
            }
            out.push_str(rest);
        }
        out
    }
}

// Puts the marker before every call that has none yet.
fn mark_calls(s: &str, site: &str) -> String {
    let mut out = String::new();
    // `foo(x)`
    if s.starts_with(|c: char| c == '\u{1}' || c.is_alphabetic()) {
        out.push_str(site);
    }
    let mut from = 0;
    for (k, hit) in s.match_indices(['.', '[', '/', '%']) {
        let mut before = s[..k].chars();
        let mut last = before.next_back().unwrap_or(' ');
        let mut at = k;
        let starts = match hit {
            "." if s.ends_with(')') && s[..k].chars().all(|c| in_name(c) || "@.".contains(c)) && s[k + 1..].starts_with('(') => true, // `f.(x)`
            "." => last != '.' && last != ' ' && s[k + 1..].starts_with(|c: char| c.is_ascii_lowercase() || c == '$' || c == '\u{1}'),
            "[" => in_name(last) || [')', ']', '}'].contains(&last),
            _ if last == ' ' && k > 0 && s[k + 1..].starts_with(' ') => {
                last = before.next_back().unwrap_or(' ');
                at = k - 1;
                true
            }
            _ => false,
        };
        if starts && last < FIRST_MARK {
            out.push_str(&s[from..at]);
            out.push_str(site);
            from = at;
        }
    }
    out.push_str(&s[from..]);
    out
}

// `col` counts characters. rustc says how far to the right that is.
fn as_shown(lines: &Option<Vec<String>>, line: usize, col: usize) -> usize {
    match lines {
        Some(lines) if col > 1 && line > 0 && line <= lines.len() => {
            let before: String = lines[line - 1].chars().take(col - 1).collect();
            if before.is_ascii() && !before.contains('\t') { col } else { column_after(&before) }
        }
        _ => col,
    }
}

// The closures and `async` blocks of a function have numbers, and those inside of another start over. rustc gives them out as it
// expands macros: first come all that are in none, then what the first macro turned into.
fn number_closures(written: &[Written], of: &str, out: &mut Vec<(usize, String)>) {
    let mut direct: Vec<(&Vec<usize>, usize)> = Vec::new();
    let mut i = 0;
    while i < written.len() {
        direct.push((&written[i].calls, i));
        i += 1 + written[i].inside;
    }
    direct.sort_by_key(|d| d.0);
    for (n, (_, i)) in direct.into_iter().enumerate() {
        let name = format!("{}{{closure#{}}}", of, n);
        if written[i].inside > 0 {
            number_closures(&written[i + 1..i + 1 + written[i].inside], &format!("{}::", name), out);
        }
        out.push((written[i].id, name));
    }
}

// Before 2021, `panic!()` and `panic!("so")` go to `std::panicking::begin_panic`, and all others to `core::panicking::panic_fmt`.
fn by_begin_panic(name: &str, args: &Vec<Expr>) -> bool {
    let message = if name == "panic" { args.first() } else if name == "assert" && args.len() == 2 { args.get(1) } else { None };
    matches!(message.map(|m| &m.kind), Some(ExprKind::Format(ps)) if ps.iter().all(|p| p.arg.is_none()))
}

// What a backtrace calls a function: `a::f`, `<a::Point<_>>::new`, `<a::Point<_> as a::Shape>::area::<_>`.
fn shown_name(f: &FnDef, sig: &Sig, cx: &Cx, main: &str) -> String {
    let own = f.generics.iter().filter(|g| !g.name.starts_with("impl#ret")).count();
    let args = if own == 0 { String::new() } else { format!("::<{}>", vec!["_"; own].join(", ")) };
    // `a::inner::<impl Shape for Point>::area`, if the impl is in another place than either.
    let mut path = f.path.clone();
    if let Some(from) = path.find("<impl ") {
        let mut depth = 0;
        let to = from + path[from..].chars().position(|c| {
            depth += if c == '<' { 1 } else if c == '>' { -1 } else { 0 };
            depth == 0
        }).unwrap_or(0);
        let inner = &path[from + 6..to];
        let of = inner.split_once(" for ").map_or(format!("<{}>", inner), |(shape, ty)| format!("<{} as {}>", ty, shape));
        path = format!("{}{}", of, &path[to + 1..]);
    }
    if path.starts_with('<') {
        return path + &args;
    }
    let of = if !sig.owner.is_empty() {
        path.len().checked_sub(f.name.len() + 2).map(|n| &path[..n])
    } else {
        // Is it one inside of a method, `a::Point::new::helper`?
        path.match_indices("::").map(|(k, _)| &path[..k]).skip(1).find(|p| {
            let name = p.split('<').next().unwrap_or("");
            cx.is_user(name.strip_prefix(main).and_then(|n| n.strip_prefix("::")).unwrap_or(name))
        })
    };
    match of {
        Some(t) => format!("<{}{}>{}{}", if sig.in_trait { "_ as " } else { "" }, t, &path[t.len()..], args),
        None => path + &args,
    }
}

// Where core/src/ops/function.rs has the method by which something is called.
fn fn_line(called: &str) -> Option<usize> {
    match called {
        "Fn" => Some(79),
        "FnMut" => Some(166),
        "FnOnce" => Some(250),
        _ => None,
    }
}

// The x of `&x` and `Box::new(x)`.
fn held_by(e: &Expr) -> &Expr {
    match &e.kind {
        ExprKind::Ref(_, x) => x,
        ExprKind::Call(f, args) if args.len() == 1 => match &f.kind {
            ExprKind::Path(p) if p.canon.len() == 2 && p.canon[1] == "new" && ["Box", "Rc", "Arc"].contains(&p.canon[0].as_str()) => &args[0],
            _ => e,
        },
        _ => e,
    }
}

impl Gen {
    // Generates code for `e`, and marks what may panic in it.
    pub fn sited(&mut self, e: &Expr, f: &dyn Fn(&mut Gen) -> String) -> String {
        let at = self.enter_site(e);
        let s = f(self);
        self.leave_site(at, s)
    }

    // => the marker for this, and where it was, for `leave_site`
    pub fn enter_site(&mut self, e: &Expr) -> (String, String, bool) {
        let site = self.site_of(e);
        // Plain assignments: this happens for every expression there is.
        let outer = std::mem::replace(&mut self.sites.here, site.clone());
        let was_planted = std::mem::replace(&mut self.sites.planted, false);
        self.note_passed(e);
        self.note_object(e);
        (site, outer, was_planted)
    }

    pub fn leave_site(&mut self, at: (String, String, bool), s: String) -> String {
        let (site, outer, was_planted) = at;
        let planted = self.sites.planted;
        self.sites.planted = was_planted;
        self.sites.here = outer;
        if site.is_empty() || planted { s } else { mark_calls(&s, &site) }
    }

    // The marker for a function's own `def`: what holds for all of it that says nothing else.
    pub fn def_mark(&mut self, sig: usize, f: &FnDef, tracked: bool) -> String {
        if !f.at.is_empty() {
            return self.sites.mark_std(own_place(&f.at), ',', 0);
        }
        if is_lib_line(f.line) {
            return self.sites.mark(0, 0, '^');
        }
        if let Some(mark) = self.sites.named.get(&sig) {
            return mark.clone();
        }
        self.sites.names.push(shown_name(f, &self.cx.sigs[sig], &self.cx, &self.crate_name));
        let mark = self.sites.marker((f.line, if f.line == 0 { 0 } else { f.col }, if tracked { '(' } else { ':' }, self.sites.names.len()));
        self.sites.named.insert(sig, mark.clone());
        mark
    }

    // `braces` for a closure or an `async` block, whose marker comes after the `{`.
    pub fn closure_braces(&mut self, e: &Expr, params: &str, body: &str) -> String {
        if self.cx.in_lib {
            return braces(params, body);
        }
        if self.numbered != self.def_sig + 1 {
            self.numbered = self.def_sig + 1;
            let f = Rc::clone(&self.cx.defs[self.def_sig]);
            let mut names = Vec::new();
            number_closures(&f.closures, if f.is_async { "{closure#0}::" } else { "" }, &mut names);
            for (id, name) in names {
                let (line, col) = self.places.get(&id).copied().filter(|_| self.lines).unwrap_or((0, 0));
                let mark = self.sites.closure_mark(&name, line, if line == 0 { 0 } else { col });
                self.sites.closures.insert(id, mark);
            }
        }
        braces_at(self.sites.closures.get(&e.id).map_or("", |mark| mark), params, body)
    }

    // Which arguments are functions that whoever is called knows by their own type?
    fn note_passed(&mut self, e: &Expr) {
        let (sig, args) = match &e.kind {
            ExprKind::Method(_, _, _, args) => (self.cx.res.get(&e.id).map(|r| r.callee.sig), args),
            ExprKind::Call(f, args) => (self.cx.calls.get(&f.id).map(|c| c.sig), args),
            _ => return,
        };
        let Some(sig) = sig.map(|s| &self.cx.sigs[s]) else { return };
        for (i, a) in args.iter().enumerate() {
            // std.rsi writes `Fn` for all three.
            let once = ["Option", "Result", "bool", "Entry", "OnceCell", "OnceLock", "Once", "thread"].contains(&sig.owner.as_str());
            let called = match sig.params.get(i) {
                _ if !sig.user => if once { "FnOnce" } else { "FnMut" },
                Some(Ty::Param(p)) => sig.bounds.iter().find(|g| g.name == *p).map(|g| g.called.as_str()).unwrap_or(""),
                _ => "",
            };
            let Some(line) = fn_line(called) else { continue };
            if matches!(&a.kind, ExprKind::Path(_)) {
                self.passed.insert(a.id, line);
            }
        }
    }

    // Which `call` of core/src/ops/function.rs calls a #[track_caller] function that is a `dyn Fn` now, if `have` is one.
    fn dyn_line(&self, have: &Ty, want: &Ty) -> Option<usize> {
        let (Ty::Con(n, item), Ty::Con(m, of)) = (have, want) else { return None };
        if m == "once" || m == "also" {
            return self.dyn_line(have, &of[0]);
        }
        let sig: usize = match item.get(1) {
            Some(Ty::Con(id, _)) if n == "fnitem" && m == "dynfn" => id.strip_prefix('@')?.parse().ok()?,
            _ => return None,
        };
        if !self.is_tracked(sig) {
            return None;
        }
        fn_line(&con_name(of.get(1)?))
    }

    // `&show` or `Box::new(show)` as a `dyn Fn`: the function is written right there.
    fn note_object(&mut self, e: &Expr) {
        if !self.cx.asks_caller || !self.dyn_fns || !self.cx.fine || self.cx.in_lib {
            return;
        }
        let Some(want) = self.cx.expect.get(&e.id) else { return };
        let want = self.cx.exact(want);
        let x = held_by(e);
        let want = if x.id == e.id { Some(want) } else { behind(&want) };
        if let (ExprKind::Path(_), Some(want), true) = (&x.kind, want, self.cx.calls.contains_key(&x.id)) {
            if let Some(line) = self.dyn_line(&self.cx.exact(&self.cx.types[x.id]), &want) {
                self.passed.insert(x.id, line);
            }
        }
    }

    // `f`, `&f` or a Box with it, where a variable holds the function: what calls that is in between now.
    pub fn called_as_object(&mut self, s: String, e: &Expr) -> String {
        if !self.cx.asks_caller || !self.dyn_fns || !self.cx.fine || self.cx.in_lib {
            return s;
        }
        let Some(want) = self.cx.expect.get(&e.id) else { return s };
        let (have, want) = (&self.cx.exact(&self.cx.types[e.id]), &self.cx.exact(want));
        let line = self.dyn_line(have, want).or_else(|| self.dyn_line(&behind(have)?, &behind(want)?));
        let inner = held_by(e);
        match line {
            Some(line) if !self.passed.contains_key(&inner.id) => {
                let mark = self.sites.mark_std(&format!("core/src/ops/function.rs:{}:5", line), ',', 0);
                format!("({}).then {{ |f| ->(*a) {{ f{}.(*a) }} }}", s, mark)
            }
            _ => s,
        }
    }

    // Where a future comes from, for programs that may poll one too often.
    pub fn future_site(&mut self, from: Option<(usize, usize)>) -> String {
        match from {
            Some((line, col)) if self.polls && !self.cx.in_lib => self.sites.mark(line, col, '~'),
            _ => String::new(),
        }
    }

    // `let f = show;` without a type makes f that very function, and no pointer to one.
    pub fn note_items(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Path(_) => {
                if self.cx.calls.get(&e.id).is_some_and(|c| self.is_tracked(c.sig)) {
                    self.items.insert(e.id);
                }
            }
            ExprKind::Tuple(list) => list.iter().for_each(|x| self.note_items(x)),
            ExprKind::Array(list, _) => {
                let first = list.first().and_then(|x| self.cx.calls.get(&x.id)).map(|c| c.sig);
                if list.iter().all(|x| matches!(x.kind, ExprKind::Path(_)) && self.cx.calls.get(&x.id).map(|c| c.sig) == first) {
                    list.iter().for_each(|x| self.note_items(x));
                }
            }
            _ => {}
        }
    }

    // Calls to a function that is only a value here. Whoever is given it calls it from somewhere in std,
    // unless it goes through a pointer: then a #[track_caller] function can only name itself.
    pub fn mark_value(&mut self, e: &Expr, tracked: bool) -> String {
        if self.cx.in_lib {
            return String::new();
        }
        let line = self.passed.get(&e.id).copied();
        if tracked && line.is_none() && self.dyn_fns {
            finer(NAMED); // does it become a `dyn Fn`?
        }
        if tracked && self.items.contains(&e.id) {
            return self.sites.marker((self.def_at.0, 0, '>', 0));
        }
        let kind = if tracked && line.is_none() { '@' } else { ',' };
        self.sites.mark_std(&format!("core/src/ops/function.rs:{}:5", line.unwrap_or(250)), kind, 0)
    }

    // An attribute on a trait's method holds for every impl of it.
    pub fn is_tracked(&self, sig: usize) -> bool {
        let s = &self.cx.sigs[sig];
        // So the attribute is on the method in the trait: std's own Index has it.
        self.cx.defs[sig].tracked || s.user && ["Index", "IndexMut"].contains(&s.trait_name.as_str()) || self.cx.traits.get(&s.trait_name).map(|t| t.fns.iter().any(|f| f.tracked && f.name == s.name)).unwrap_or(false)
    }

    // The marker for one of std's own functions, which says so itself if it is not #[track_caller].
    fn mark_at(&mut self, at: &str, name: &str, recv: &str) -> String {
        // The methods of all integer types are one macro, which says where it was used.
        let place = match at {
            "int" => format!("core/src/num/mod.rs:{}:5", INTS.iter().find(|(n, _)| *n == recv).map(|(_, l)| *l).unwrap_or(0)),
            "radix" => format!("core/src/num/mod.rs:{}:1", if is_signed(recv) { 1888 } else { 1889 }),
            "fclamp" => (if recv == "f32" { "core/src/num/f32.rs:1441:9" } else { "core/src/num/f64.rs:1420:9" }).to_string(),
            _ => at.to_string(),
        };
        let kind = if at == "int" { overflow_in(name).unwrap_or('+') } else { ',' };
        self.sites.mark_std(&place, kind, 0)
    }

    // Where a panic in this very expression, not in a part of it, comes from.
    fn site_of(&mut self, e: &Expr) -> String {
        // Most of what there is has no place; the guards below make asking expensive.
        match &e.kind {
            ExprKind::Path(_) | ExprKind::Str(_) | ExprKind::Field(_, _) | ExprKind::Ref(_, _) | ExprKind::If(_, _, _) | ExprKind::Int(_, _) => return String::new(),
            _ => {}
        }
        let mut kind = ',';
        let mut said = 0;
        let mut std = None;
        let mut hidden = false;
        match &e.kind {
            ExprKind::Method(_, _, _, _) | ExprKind::Call(_, _) | ExprKind::Index(_, _) if self.cx.in_lib => return String::new(),
            ExprKind::Method(_, name, _, _) => {
                let Some(c) = self.cx.res.get(&e.id).map(|r| &r.callee) else { return String::new() };
                hidden = self.hides_tracked(c.sig, &c.self_ty);
                if !hidden && !self.may_panic(c.sig, name) {
                    return String::new();
                }
                std = Some((c.sig, c.self_ty.clone()));
            }
            // `f()`, where f may be a function that asks who calls it.
            ExprKind::Call(f, _) if (self.lines || !self.items.is_empty() && self.is_place(f)) && self.cx.calls.get(&f.id).is_none() => {}
            ExprKind::Call(f, _) => {
                let Some(c) = self.cx.calls.get(&f.id) else { return String::new() };
                hidden = self.hides_tracked(c.sig, &c.self_ty);
                if !hidden && !self.may_panic(c.sig, &self.cx.sigs[c.sig].name) {
                    return String::new();
                }
                std = Some((c.sig, c.self_ty.clone()));
            }
            ExprKind::Binary(op, _, _) | ExprKind::Assign(op, _, _) => {
                kind = match op.trim_end_matches('=') {
                    "+" => '+',
                    "-" => '-',
                    "*" => '*',
                    "/" => '/',
                    "%" => '%',
                    "<<" | ">>" => ',',
                    _ => return String::new(),
                }
            }
            ExprKind::Unary(op, a) if op == "-" && !matches!(&a.kind, ExprKind::Int(_, _)) => kind = '!',
            ExprKind::Index(_, _) => {}
            ExprKind::Macro(name, args) => {
                let name = name.trim_start_matches("debug_");
                // `{:1$}` can ask for too much.
                let wide = args.iter().any(|a| matches!(&a.kind, ExprKind::Format(ps) if ps.iter().any(|p| !p.spec_args.is_empty())));
                if !wide && !["panic", "unreachable", "todo", "unimplemented", "assert", "assert_eq", "assert_ne"].contains(&name) {
                    return String::new();
                }
                if self.cx.edition(e.id) < 2021 && by_begin_panic(name, args) {
                    kind = '<';
                }
                // Told apart from one with a message by the unit after it.
                if let ("assert", 3, Some(ExprKind::Str(text))) = (name, args.len(), args.get(1).map(|a| &a.kind)) {
                    kind = '=';
                    said = self.sites.text(text);
                }
            }
            _ => return String::new(),
        }
        // In std's own code, and in a #[track_caller] function, there is no column: it is up to the caller.
        if self.cx.in_lib {
            let at = self.def_std.clone();
            return if at.is_empty() { self.sites.marker((0, 0, kind, said)) } else { self.sites.mark_std(&at, kind, said) };
        }
        if let Some((sig, of)) = std {
            let def = Rc::clone(&self.cx.defs[sig]);
            let whole = of.clone();
            let of_ty = self.cx.full(&of);
            let of = con_name(&of_ty);
            if let ("clone" | "cloned" | "to_vec" | "to_owned" | "unwrap_or_clone" | "extend_from_slice", false) = (def.name.as_str(), self.cx.sigs[sig].user) {
                // (A method of a Box is filed under what is in there.)
                let recv = if let ExprKind::Method(recv, _, _, _) = &e.kind { unborrowed(&self.exact_ty(recv)).clone() } else { unit() };
                let of = if clone_place(&recv).is_some() { recv } else { self.cx.exact(&whole) };
                let first = |place: &'static str| payload(&of).iter().rev().find_map(|t| clone_place(unborrowed(t))).map(|p| if p.is_empty() { place } else { p });
                let place = match def.name.as_str() {
                    "clone" => clone_place(&of).filter(|p| !p.is_empty()),
                    "cloned" if is_con(&of, "Option") => first("core/src/ops/function.rs:250:5"),
                    "cloned" if is_con(&of, "Result") => first("core/src/result.rs:1744:24"),
                    "to_owned" if clone_place(&of) == Some("") => Some("alloc/src/borrow.rs:78:14"),
                    "to_vec" | "to_owned" => first("alloc/src/slice.rs:432:38"),
                    "unwrap_or_clone" => {
                        let ExprKind::Call(_, args) = &e.kind else { return String::new() };
                        first(if is_arc(&self.cx.exact(&self.cx.types[args[0].id])) { "alloc/src/rcs/arc.rs:2753:59" } else { "alloc/src/rcs/rc.rs:2312:56" })
                    }
                    "extend_from_slice" => first("core/src/ops/function.rs:166:5"),
                    _ => None,
                };
                if let Some(place) = place {
                    return self.own_line(e) + &self.sites.mark_clone(place);
                }
            }
            if !def.at.is_empty() && !self.cx.sigs[sig].user {
                let at = if def.at == "align" { aligner(&of_ty) } else { &def.at };
                let site = self.mark_at(at, &def.name, &of);
                return self.own_line(e) + &site;
            }
            kind = if hidden { '@' } else if is_int(&of) { overflow_in(&def.name).unwrap_or(',') } else { ',' };
        }
        if self.tracked {
            let site = self.sites.marker((self.def_at.0, 0, kind, said));
            return self.own_line(e) + &site;
        }
        match self.written_at(e) {
            Some((line, col)) => self.sites.marker((line, if line == 0 { 0 } else { col }, kind, said)),
            None => String::new(),
        }
    }

    // With `-g`, for backtraces: where this is, if a panic in there blames another place.
    fn own_line(&mut self, e: &Expr) -> String {
        match self.written_at(e).filter(|(line, _)| self.lines && *line > 0) {
            Some((line, col)) => self.sites.mark(line, col, ','),
            None => String::new(),
        }
    }

    fn written_at(&self, e: &Expr) -> Option<(usize, usize)> {
        let mut own = false; // whether parentheses around it count
        let mut at = e;
        if let ExprKind::Index(base, i) = &e.kind {
            // Arrays and slices are indexed by the compiler, everything else by a method at the `[`.
            let t = self.ty(base);
            if !self.cx.indexed.contains(&e.id) && (con_name(&t) == "Array" || is_slice(&t)) && is_int(&con_name(&self.ty(i))) {
                own = true;
                while let ExprKind::Method(x, _, _, _) | ExprKind::Field(x, _) | ExprKind::Index(x, _) | ExprKind::Try(x) | ExprKind::Call(x, _) = &at.kind {
                    if self.starts.contains_key(&at.id) {
                        break;
                    }
                    at = x;
                }
            }
        }
        let place = if at.id == e.id && !own { None } else { self.starts.get(&at.id).copied() };
        place.or(self.places.get(&at.id).copied())
    }

    // `#[track_caller]` on an impl's method, but not on the trait's: called by way of a `dyn`, it names itself.
    fn hides_tracked(&self, sig: usize, of: &Ty) -> bool {
        let s = &self.cx.sigs[sig];
        s.user && !s.trait_name.is_empty() && is_dyn(&strip(&self.cx.full(of))) && !self.is_tracked(sig)
            && self.cx.sigs.iter().zip(&self.cx.defs).any(|(o, d)| d.tracked && o.name == s.name && o.trait_name == s.trait_name)
    }

    // A function of the program's own panics in its own code, which has markers of its own.
    fn may_panic(&self, sig: usize, name: &str) -> bool {
        // For a backtrace whatever may run code of the program's counts, too. (Not `s.as_bytes()[a..b]`, where the index is to blame.)
        if self.lines && !name.starts_with("as_") && !["bytes", "chars", "char_indices", "iter", "iter_mut", "len"].contains(&name) {
            return true;
        }
        let line = self.cx.defs[sig].line;
        if self.cx.sigs[sig].user || is_lib_line(line) {
            return is_lib_line(line) || self.is_tracked(sig);
        }
        !self.cx.defs[sig].at.is_empty() || !QUIET.contains(&name)
    }

    // Takes the markers out of the program, and says what they said: the line that maps one to the other.
    pub fn strip(&self, text: &str) -> (String, String) {
        let mut out = String::new();
        let mut table = String::new();
        let mut files: Vec<String> = Vec::new();
        let mut names: HashMap<usize, usize> = HashMap::new();
        let mut uneven: HashMap<usize, Option<Vec<String>>> = HashMap::new();
        let mut line_start = 0;
        let mut order: HashMap<usize, usize> = HashMap::new();
        let mut called: Vec<usize> = Vec::new(); // those of the names that come up
        let mut last = usize::MAX; // the site before, if on the same line
        let (mut col, mut file, mut from) = (0, 0, 0);
        for (k, piece) in text.split(MARK).enumerate() {
            let mut rest = piece;
            if k > 0 {
                let mut n = 0;
                loop {
                    let c = rest.chars().next().unwrap();
                    rest = &rest[c.len_utf8()..];
                    let c = c as usize;
                    if c < 0x100000 {
                        n += c - 0xF0000;
                        break;
                    }
                    n = (c - 0x100000) * BASE;
                }
                if n != last {
                    last = n;
                    let (line, at, kind, said) = self.sites.list[n];
                    let (path, line, at) = if line > 0 || at == 0 {
                        let base = line - line_in_file(line);
                        let lines = uneven.entry(base).or_insert_with(|| uneven_lines(base));
                        (base, line_in_file(line), as_shown(lines, line_in_file(line), at))
                    } else {
                        let parts: Vec<&str> = self.sites.outside[at - 1].split(':').collect();
                        (usize::MAX - at, parts[1].parse().unwrap(), parts[2].parse().unwrap())
                    };
                    let next = match names.get(&path) {
                        Some(k) => *k,
                        None => {
                            let name = if path > usize::MAX / 2 { std_file(&self.sites.outside[usize::MAX - path - 1]) } else if path == 0 { String::new() } else { file_of(path + 1) };
                            files.push(name);
                            names.insert(path, files.len() - 1);
                            files.len() - 1
                        }
                    };
                    let now = out.len() - line_start;
                    for d in [now as i64 - col as i64, next as i64 - file as i64, line as i64 - from as i64, at as i64] {
                        digits(d, &mut table);
                    }
                    if [':', '(', '|'].contains(&kind) {
                        let k = *order.entry(said).or_insert_with(|| {
                            called.push(said - 1);
                            called.len() - 1
                        });
                        digits(k as i64, &mut table);
                    } else if said > 0 {
                        digits(said as i64 - 1, &mut table);
                    }
                    table.push(kind);
                    (col, file, from) = (now, next, line);
                }
            }
            out.push_str(rest);
            if let Some(k) = rest.rfind('\n') {
                table.push_str(&";".repeat(rest.matches('\n').count()));
                line_start = out.len() - (rest.len() - k - 1);
                col = 0;
                last = usize::MAX;
            }
        }
        if files.is_empty() {
            return (out, String::new());
        }
        let list: Vec<String> = files.iter().map(|f| quoted(f)).collect();
        let texts: Vec<String> = self.sites.texts.iter().map(|t| quoted(t)).collect();
        let texts = if texts.is_empty() { String::new() } else { format!(", [{}]", texts.join(", ")) };
        let names = called.iter().map(|k| self.sites.names[*k].as_str()).collect::<Vec<_>>().join("|");
        let texts = if names.is_empty() { texts } else { format!("{}, names: {}{}", texts, quoted(&names), if self.lines { ", lines: true" } else { "" }) };
        let rows = out.matches('\n').count();
        (out, format!("Rust.places {}, [{}], \"{}\"{}", rows, list.join(", "), table.trim_end_matches(';'), texts))
    }
}

// A number in base 32, lowest digits first, the sign in its lowest bit: what source maps use, in
// letters that mean nothing in a Ruby string.
fn digits(n: i64, out: &mut String) {
    let mut n = if n < 0 { (-n as usize) * 2 + 1 } else { n as usize * 2 };
    loop {
        let d = n % 32 + if n >= 32 { 32 } else { 0 };
        out.push(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_."[d] as char);
        n /= 32;
        if n == 0 {
            return;
        }
    }
}
