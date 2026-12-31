// Formatting, printing, and the macros that do it.
use super::*;

// What std calls the iterators that its collections make.
pub(super) fn iter_name(owner: &str, name: &str, item: &Ty) -> Option<&'static str> {
    Some(match (owner, name) {
        ("Vec" | "Array", "iter" | "iter_mut" | "into_iter") => match item {
            Ty::Ref(_) => "Iter",
            Ty::RefMut(_) => "IterMut",
            _ => "IntoIter",
        },
        ("Vec", "drain") => "Drain",
        ("Option", "iter") => "option Iter",
        ("Option", "into_iter") if !matches!(item, Ty::Ref(_) | Ty::RefMut(_)) => "option IntoIter",
        ("str", "chars") => "Chars",
        ("str", "bytes") => "Bytes",
        ("str", "char_indices") => "CharIndices",
        ("BTreeMap" | "HashMap", "iter" | "keys" | "values" | "into_iter" | "range" | "iter_mut" | "values_mut" | "range_mut" | "into_keys" | "into_values") => "[]",
        ("HashSet", "iter" | "into_iter" | "drain") | ("HashMap", "drain") => "[]",
        ("BTreeSet", "iter") | ("BinaryHeap", "iter") => "Iter",
        ("BTreeSet", "into_iter") => "IntoIter units",
        ("BTreeSet", "range") => "Range units",
        ("LinkedList", "iter") => "Iter counted",
        ("LinkedList", "iter_mut") => "IterMut counted",
        ("LinkedList" | "VecDeque" | "BinaryHeap", "into_iter") => "IntoIter",
        ("iter", "once") => "Once",
        ("iter", "empty") => "Empty",
        ("Vec", "extract_if") => "ExtractIf parts",
        ("LinkedList" | "BTreeMap" | "BTreeSet", "extract_if") => "ExtractIf peek",
        ("HashMap" | "HashSet", "extract_if") => "ExtractIf",
        _ => return None,
    })
}

// `{:x}` and its like show a negative number's bits.
pub(super) fn radix_view(s: &str, t: &str, spec: &str) -> String {
    if is_int(t) && is_signed(t) && ["x", "X", "b", "o", "x?", "X?"].iter().any(|k| spec.ends_with(k)) {
        return format!("{}.as_u{}", atom(s), &t[1..]);
    }
    s.to_string()
}

// `{ "text" }`, see `panic_args`.
fn wrapped(a: &Expr) -> Option<&Expr> {
    match &a.kind {
        ExprKind::Block(Block { stmts, tail: Some(x) }) if stmts.is_empty() && crate::parser::fixed_text(x) => Some(x),
        _ => None,
    }
}

// A message with something printed in it is a String to whoever catches the panic, and what Ruby finds written out is frozen.
fn thawed(e: &Expr, text: &str) -> &'static str {
    let fixed = |p: &Piece| p.arg.as_ref().is_none_or(|a| written_out(a, &p.spec).is_some());
    if !text.contains("#{") && matches!(&e.kind, ExprKind::Format(ps) if !ps.iter().all(fixed)) { "+" } else { "" }
}

impl Gen {
    // format!() in a program that may look at the capacity of what comes out: std starts with a guess,
    // and then writes piece by piece.
    pub(super) fn measured(&mut self, pieces: &Vec<Piece>, f: &Expr) -> String {
        let lits: usize = pieces.iter().map(|p| p.lit.len()).sum();
        let guess = if pieces[0].lit.is_empty() && lits < 16 { 0 } else { lits * 2 };
        format!("Rust.formatted({}, {})", guess, self.arguments(f))
    }

    pub(super) fn interp(&mut self, pieces: &Vec<Piece>) -> String {
        self.settle_args(pieces);
        let mut out = String::new();
        self.ends_clean = false;
        for p in pieces {
            out.push_str(&escape(&p.lit));
            self.ends_clean = !p.lit.is_empty() && !p.lit.ends_with('\n');
            if let Some(a) = &p.arg {
                let a = wrapped(a).unwrap_or(a);
                if let Some(s) = written_out(a, &p.spec) {
                    out.push_str(&escape(&s));
                    self.ends_clean = !s.is_empty() && !s.ends_with('\n');
                    continue;
                }
                if p.spec.contains('?') {
                    let mut whole = self.cx.exact(&self.cx.types[a.id]);
                    while let Ty::Ref(x) | Ty::RefMut(x) = whole {
                        whole = *x;
                    }
                    if is_mark(&whole, "SyncView") && p.spec.ends_with('?') {
                        out.push_str("SyncView { .. }");
                        self.ends_clean = true;
                        continue;
                    }
                    self.refuse_shapeless(&whole, a.line);
                }
                let parts = self.format_arg(a, p);
                let s = parts[0].clone();
                let t = con_name(&self.ty(a));
                let plain = is_int(&t) || t == "f32" || self.cx.is_user(&t) || ["str", "String", "char", "bool"].contains(&t.as_str());
                let code = if p.spec.is_empty() {
                    if plain { s } else { format!("Rust.display({})", s) }
                } else if p.spec == "?" && !self.shows_borrow(a) {
                    format!("Rust.debug({})", s)
                } else {
                    format!("Rust.fmt({}{})", parts.join(", "), self.debug_bits(a, &p.spec))
                };
                self.ends_clean = is_int(&t) || is_float(&t) || t == "bool" || p.spec == "?" && self.debugs_plainly(&self.own_ty(a));
                out.push_str(&format!("#{{{}}}", code));
            }
        }
        out
    }

    // Rust::Arguments[..]: the pieces of a format string, still apart.
    pub(super) fn arguments(&mut self, e: &Expr) -> String {
        let mut out: Vec<String> = Vec::new();
        let mut lit = String::new();
        if let ExprKind::Format(pieces) = &e.kind {
            self.settle_args(pieces);
            for p in pieces {
                lit.push_str(&p.lit);
                if let Some(a) = &p.arg {
                    if let Some(s) = p.arg.as_ref().and_then(|a| written_out(a, &p.spec)) {
                        lit.push_str(&s);
                        continue;
                    }
                    if !lit.is_empty() {
                        out.push(format!("\"{}\"", escape(&lit)));
                        lit = String::new();
                    }
                    let parts = self.format_arg(a, p).join(", ");
                    // As keywords in a call; in a list they are a hash at the end.
                    out.push(format!("[{}{}]", parts, self.debug_bits(a, &p.spec)));
                }
            }
        }
        if !lit.is_empty() {
            out.push(format!("\"{}\"", escape(&lit)));
        }
        format!("Rust::Arguments[{}]", out.join(", "))
    }

    // The value to print, its spec if it has one, and any width or precision the spec asks for.
    pub(super) fn format_arg(&mut self, a: &Expr, p: &Piece) -> Vec<String> {
        if self.says_names && p.spec.ends_with('?') && !is_fine() {
            let t = strip(&self.cx.exact(&self.cx.types[a.id]));
            if self.remembered("names", &t, &|| self.prints_names(&t)) {
                finer(NAMED);
            }
        }
        let t = self.ty(a);
        let shown = if self.cx.low && p.spec.ends_with('p') { self.address_of(a) } else { self.shown(a) };
        let whole = self.own_ty(a);
        let mut out = vec![radix_view(&shown, &con_name(&t), &p.spec)];
        if !p.spec.is_empty() {
            if p.spec.ends_with('?') && is_con(&t, "Iter") && self.is_printable(a) {
                self.found.want("iterators".to_string());
            } else if p.spec.ends_with('?') && self.shows_iter(&whole) && (!is_con(&strip(&whole), "Iter") || has_no_source(a)) {
                // Out of a field or a parameter it may be any iterator. It knows what std calls it, or else
                // refuses to be printed when it comes to that.
                self.found.want("iterators".to_string());
                self.found.want("untraced iterators".to_string());
            } else if p.spec.ends_with('?') && self.shows_iter(&whole) {
                die(a.line, "`{:?}` on an iterator would print the private parts of std's; collect it first");
            }
            // `P` is the address of what a reference points at; `p` lets the type itself decide.
            let spec = match &p.spec {
                s if s.ends_with('p') && self.own_ty(a) != t => format!("{}P", &s[..s.len() - 1]),
                s => s.clone(),
            };
            out.push(format!("\"{}\"", escape(&spec)));
            for x in &p.spec_args {
                let x = self.shown(x);
                out.push(x);
            }
        }
        out
    }

    // Whether printing these could fail, or go to something that sees the pieces.
    pub(super) fn may_stop(&mut self, e: &Expr) -> bool {
        self.sinks || self.may_fail(e)
    }

    // May printing this stop in the middle? What came before is out by then.
    pub(super) fn breaks_off(&mut self, e: &Expr) -> bool {
        if (self.fails || self.interrupts) && self.may_fail(e) {
            return true;
        }
        let ExprKind::Format(pieces) = &e.kind else { return false };
        !self.brittle.is_empty() && pieces.iter().any(|p| {
            p.arg.as_ref().is_some_and(|a| {
                let t = self.ty(a);
                self.compares_oddly(&t, &|n| self.brittle.contains(n) || n.starts_with("dyn"))
            })
        })
    }

    pub(super) fn may_fail(&mut self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Format(pieces) => pieces.iter().any(|p| match &p.arg {
                Some(a) => {
                    let t = con_name(&self.ty(a));
                    !(is_int(&t) || is_float(&t) || ["str", "String", "char", "bool", "()"].contains(&t.as_str()))
                }
                None => false,
            }),
            _ => false,
        }
    }

    pub fn shown(&mut self, a: &Expr) -> String {
        match self.settled.iter().rev().find(|(id, _)| *id == a.id) {
            Some((_, name)) => name.clone(),
            None => self.rv(a),
        }
    }

    // Rust evaluates each argument of a format string once, in the order they are written, and only
    // then starts printing. Where Ruby's interpolation would show the difference, they go into
    // variables first. Captured names come last, which their ids say too.
    pub(super) fn settle_args(&mut self, pieces: &Vec<Piece>) {
        for p in pieces.iter().filter(|p| !p.spec.is_empty()) {
            let tr = match p.spec.chars().last() {
                Some('x') => "LowerHex",
                Some('X') => "UpperHex",
                Some('b') => "Binary",
                Some('o') => "Octal",
                Some('e') => "LowerExp",
                Some('E') => "UpperExp",
                _ => continue,
            };
            if let Some(a) = &p.arg {
                self.formats_as(tr, &self.own_ty(a));
            }
        }
        let mut used: Vec<Expr> = Vec::new();
        for p in pieces {
            used.extend(p.spec_args.iter().cloned());
            used.extend(p.arg.iter().cloned());
        }
        let mut last = 0;
        let mut needed = false;
        for (i, a) in used.iter().enumerate() {
            if self.is_fixed(a) {
                continue;
            }
            needed = needed || a.id <= last || used[..i].iter().any(|b| self.could_change(b, a));
            last = a.id;
        }
        if !needed {
            return;
        }
        let mut late: Vec<Expr> = used.into_iter().filter(|a| !self.is_fixed(a)).collect();
        late.sort_by_key(|a| a.id);
        late.dedup_by_key(|a| a.id);
        for a in late {
            let v = self.rv(&a);
            let name = self.temp();
            self.ahead.push(format!("{} = {}", name, v));
            self.settled.push((a.id, name));
        }
    }

    pub(super) fn is_fixed(&self, a: &Expr) -> bool {
        self.repeatable(a) || matches!(&a.kind, ExprKind::Str(_) | ExprKind::Float(_) | ExprKind::Char(_) | ExprKind::Bool(_))
    }

    // Whether working out `later` might change what `shown` looks like.
    pub(super) fn could_change(&mut self, shown: &Expr, later: &Expr) -> bool {
        if let ExprKind::Path(p) = &shown.kind {
            let mut touched = false;
            walk(later, &mut |e| {
                if let ExprKind::Path(q) = &e.kind {
                    touched = touched || q.segs == p.segs;
                }
            });
            if touched && shown.id > later.id {
                return true;
            }
        }
        let t = self.ty(shown);
        // Behind an Rc, or in a list, others can get at it too.
        self.repeatable(shown) && self.shifts(&t) || self.acts(later) && (self.has_cell(&t) || self.shows_globals(&t)) || self.is_noisy(&t) && (self.acts(later) || may_quit(later, &self.risky))
    }

    // Does printing this do something that anybody can see, other than what comes out?
    fn is_noisy(&self, t: &Ty) -> bool {
        !self.noisy.is_empty() && self.leads_to(&strip(t), &|x| self.insides(x), &|x| self.noisy.contains(&con_name(x)) || is_dyn(x) || is_con(x, "Arguments"))
    }

    // Might this change something that anybody can get at?
    pub(super) fn acts(&self, e: &Expr) -> bool {
        let mut any = self.disturbs(e);
        walk(e, &mut |x| {
            let sig = match &x.kind {
                ExprKind::Call(f, _) => match self.cx.calls.get(&f.id) {
                    Some(c) => &self.cx.sigs[c.sig],
                    None => return,
                },
                ExprKind::Method(_, _, _, _) => match self.cx.res.get(&x.id) {
                    Some(r) => &self.cx.sigs[r.callee.sig],
                    None => return,
                },
                _ => return,
            };
            let cell = sig.owner == "LocalKey" || self.cx.is_cell(&sig.owner);
            any = any || sig.user || cell && !["get", "borrow", "load"].contains(&sig.name.as_str());
        });
        any
    }

    // Is this printed by code of the program's own, in a program with statics that change?
    pub(super) fn shows_globals(&mut self, t: &Ty) -> bool {
        let own = |x: &Ty| self.cx.has_impl(x, "Display") || self.cx.has_impl(x, "Debug") && !self.cx.derives(&con_name(x), "Debug");
        let bare = strip(t);
        if !self.cx.is_user(&con_name(&bare)) || !own(&bare) {
            return false;
        }
        let statics: Vec<Ty> = self.cx.consts.values().cloned().collect();
        statics.iter().any(|x| con_name(x) == "LocalKey" || self.has_cell(x))
    }

    // Two of std's wrappers are only a mark here, and print as more than what is in them.
    pub(super) fn refuse_shapeless(&self, t: &Ty, line: usize) {
        let own = |x: &Ty| self.cx.is_user(&con_name(x)) && !self.cx.derives(&con_name(x), "Debug");
        let parts = |x: &Ty| if own(x) { Vec::new() } else { self.cx.parts_of(x).iter().map(|t| self.cx.exact(t)).collect() };
        let hidden = |x: &Ty| has_inside(x, &|x| is_mark(x, "AssertUnwindSafe") || is_mark(x, "SyncView"));
        if self.remembered("shapeless", t, &|| self.leads_to(t, &|x| payload(x).into_iter().chain(parts(x)).collect(), &hidden)) {
            die(line, "an AssertUnwindSafe or SyncView is nothing but what is in it here, so `{:?}` cannot show it");
        }
    }

    // An iterator whose every part is known, down to where the items come from, prints like std's.
    pub(super) fn is_printable(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Ref(_, x) => self.is_printable(x),
            ExprKind::Path(p) if p.segs.len() == 1 => self.variable(p).and_then(|n| self.iters.get(&n)).map(|init| self.is_printable(init)).unwrap_or(false),
            ExprKind::Call(f, _) => match (&f.kind, self.cx.calls.get(&f.id)) {
                (ExprKind::Path(p), Some(c)) => self.cx.sigs[c.sig].owner == "iter" && ["repeat", "repeat_n", "once", "successors", "empty"].contains(&p.segs[p.segs.len() - 1].as_str()),
                _ => false,
            },
            ExprKind::Method(recv, name, _, args) => {
                let sig = match self.cx.res.get(&e.id) {
                    Some(r) if !self.cx.sigs[r.callee.sig].user => &self.cx.sigs[r.callee.sig],
                    _ => return false,
                };
                let adapters = [
                    "map", "filter", "enumerate", "rev", "zip", "take", "skip", "chain", "peekable", "cloned", "copied", "step_by", "cycle", "skip_while", "take_while",
                    "inspect", "scan", "filter_map", "map_while", "by_ref", "clone", "iter", "into_iter",
                ];
                let from = self.ty(recv);
                let closed = |t: &Ty| is_con(t, "RangeInclusive") && con_name(&payload(t)[0]) == "char";
                if closed(&from) || args.first().map(|a| closed(&self.ty(a))).unwrap_or(false) {
                    return false;
                }
                if sig.owner == "Iter" || sig.name == "clone" {
                    // std counts steps through unsigned ranges in a way of its own.
                    let odd = name == "step_by" && (is_range(&from) && !is_signed(&con_name(&payload(&from)[0])) || !is_range(&from) && !is_con(&from, "Iter"));
                    return adapters.contains(&name.as_str()) && !odd && (is_range(&from) || self.is_printable(recv)) && (name != "chain" && name != "zip" || is_range(&self.ty(&args[0])) || ["Vec", "Array"].contains(&con_name(&self.ty(&args[0])).as_str()) || self.is_printable(&args[0]));
                }
                match self.cx.exact(&self.cx.types[e.id]) {
                    Ty::Con(_, item) if !item.is_empty() => iter_name(&sig.owner, name, &item[0]).is_some(),
                    _ => false,
                }
            }
            _ => false,
        }
    }

    pub(super) fn shows_iter(&self, t: &Ty) -> bool {
        let parts = |x: &Ty| if self.cx.derives(&con_name(x), "Debug") { self.insides(x) } else { payload(x).iter().map(strip).collect() };
        self.remembered("iter", t, &|| self.leads_to(&strip(t), &parts, &|x| con_name(x) == "Iter"))
    }

    pub(super) fn has_cell(&self, t: &Ty) -> bool {
        self.leads_to(&strip(t), &|x| self.insides(x), &|x| is_dyn(x) || self.cx.is_cell(&con_name(x)))
    }

    // `{:x?}` on something with negative numbers inside has to know how wide they are.
    pub(super) fn debug_bits(&mut self, a: &Expr, spec: &str) -> String {
        let t = self.ty(a);
        if spec.ends_with('?') && self.shows_borrow(a) {
            return ", refs: true".to_string();
        }
        if !(spec.ends_with("x?") || spec.ends_with("X?")) || is_int(&con_name(&t)) {
            return String::new();
        }
        let found = self.signed_widths(&t);
        match found.len() {
            0 => String::new(),
            1 => format!(", bits: {}", found[0]),
            _ => die(a.line, "`{:x?}` over signed integers of several sizes is not supported"),
        }
    }

    // Does `{:?}` say what some type is called that looks like others here?
    fn prints_names(&self, t: &Ty) -> bool {
        let shown = |x: &Ty| if !self.cx.is_user(&con_name(x)) || self.cx.derives(&con_name(x), "Debug") { self.insides(x) } else { Vec::new() };
        self.leads_to(t, &shown, &|x| (is_con(x, "PhantomData") || is_con(x, "MaybeUninit")) && is_vague(&self.cx.exact(&payload(x)[0]), &self.cx.homes))
    }

    // Programs with raw pointers have the same object for `&mut x`, but Debug follows only that one.
    pub(super) fn shows_borrow(&mut self, a: &Expr) -> bool {
        if !self.cx.low {
            return false;
        }
        let (mut borrowed, mut raw) = (false, false);
        let mut todo = vec![strip(&self.ty(a))];
        let mut seen: Vec<String> = Vec::new();
        while let Some(t) = todo.pop() {
            borrowed = borrowed || matches!(&t, Ty::RefMut(x) if self.kind(x) != Kind::InPlace);
            raw = raw || is_con(&t, "*ptr");
            if raw && borrowed {
                die(a.line, "printing `&mut` references and raw pointers in one `{:?}` is not supported");
            }
            if !is_con(&t, "*ptr") && !is_con(&t, "PhantomData") && !seen.contains(&show(&t)) {
                seen.push(show(&t));
                if let Ty::Ref(x) | Ty::RefMut(x) = &t {
                    todo.push(*x.clone());
                    continue;
                }
                todo.extend(payload(&t));
                if self.cx.derives(&con_name(&t), "Debug") {
                    todo.extend(self.cx.field_types(&t));
                }
            }
        }
        borrowed
    }

    fn signed_widths(&self, t: &Ty) -> Vec<u32> {
        let found = RefCell::new(Vec::new());
        self.leads_to(&strip(t), &|x| self.insides(x), &|x| {
            let name = con_name(x);
            if is_int(&name) && is_signed(&name) && !found.borrow().contains(&int_bits(&name)) {
                found.borrow_mut().push(int_bits(&name));
            }
            false
        });
        found.into_inner()
    }

    pub(super) fn format_of(&mut self, e: &Expr) -> String {
        match &e.kind {
            ExprKind::Format(pieces) => self.interp(pieces),
            _ => String::new(),
        }
    }

    pub(super) fn macro_call(&mut self, e: &Expr, name: &str, args: &Vec<Expr>) -> String {
        let outer = std::mem::take(&mut self.ahead);
        let s = self.macro_text(e, name, args);
        let ahead = std::mem::replace(&mut self.ahead, outer);
        if ahead.is_empty() { s } else { format!("({}; {})", ahead.join("; "), s) }
    }

    // The message of a failed assertion, which only gets worked out if it does fail.
    pub(super) fn message(&mut self, e: &Expr) -> String {
        let outer = std::mem::take(&mut self.ahead);
        let s = if self.asked { self.arguments(e) } else {
            let text = self.format_of(e);
            format!("{}\"{}\"", thawed(e, &text), text)
        };
        let ahead = std::mem::replace(&mut self.ahead, outer);
        if ahead.is_empty() { format!("{{ {} }}", s) } else { format!("{{ {}; {} }}", ahead.join("; "), s) }
    }

    // A call with a message as its block. What is made for that lives on outside of it.
    pub(super) fn with_message(&mut self, e: &Expr, call: &dyn Fn(String) -> String) -> String {
        let mark = self.temps.len();
        let text = call(self.message(e));
        let made = &self.temps[mark..];
        if made.is_empty() { text } else { format!("({} = nil; {})", made.join(" = "), text) }
    }

    pub(super) fn macro_text(&mut self, e: &Expr, name: &str, args: &Vec<Expr>) -> String {
        match name {
            "matches" => {
                let outer = std::mem::replace(&mut self.in_matches, true);
                let test = if let ExprKind::Binary(_, test, _) = &args[0].kind { test } else { &args[0] };
                self.only_tests.insert(test.id);
                let s = self.expr(&args[0]);
                self.in_matches = outer;
                s
            }
            "println" | "print" | "eprintln" | "eprint" if self.breaks_off(&args[0]) => {
                let to = if name.starts_with('e') { "$stderr" } else { "$stdout" };
                format!("{}.print_pieces({}, {}{})", if self.spawns { "Rust::Sys" } else { "Rust" }, to, self.arguments(&args[0]), if name.ends_with("ln") { ", \"\\n\"" } else { "" })
            }
            "println" | "eprintln" => {
                let s = self.format_of(&args[0]);
                let puts = if name == "println" { "puts" } else { "$stderr.puts" };
                if s.is_empty() {
                    return puts.to_string();
                }
                // `puts` swallows a trailing newline, so only use it when the text cannot end in one.
                if self.ends_clean {
                    return format!("{} \"{}\"", puts, s);
                }
                format!("{} \"{}\\n\"", puts.replace("puts", "print"), s)
            }
            "print" => format!("print \"{}\"", self.format_of(&args[0])),
            "eprint" => format!("$stderr.print \"{}\"", self.format_of(&args[0])),
            "format" => {
                // Written out, `format!` is a block with a statement in it: its temporaries end there.
                let mark = self.temps.len();
                if let (true, ExprKind::Format(pieces)) = (self.asks_capacity, &args[0].kind) {
                    let pieces = folded(pieces);
                    if pieces.iter().any(|p| p.arg.is_some()) {
                        let f = Expr { kind: ExprKind::Format(pieces.clone()), ..args[0].clone() };
                        let s = self.measured(&pieces, &f);
                        let done = self.drop_temps(mark);
                        return if done.is_empty() { s } else { format!("Rust.after({}) {{ {} }}", s, done.join("; ")) };
                    }
                }
                let s = self.format_of(&args[0]);
                let s = if s.contains("#{") { format!("\"{}\"", s) } else { format!("+\"{}\"", s) };
                let done = self.drop_temps(mark);
                if done.is_empty() { s } else { format!("Rust.after({}) {{ {} }}", s, done.join("; ")) }
            }
            "format_args" if std::mem::take(&mut self.flat) => format!("\"{}\"", self.format_of(&args[0])),
            "format_args" => self.arguments(&args[0]),
            "dbg" => {
                let text = self.expr(&args[0]);
                if let ExprKind::Tuple(items) = &args[1].kind {
                    if items.is_empty() {
                        return format!("$stderr.puts {}", text);
                    }
                }
                let v = self.val(&args[1]);
                format!("Rust.dbg({}, {})", text, v)
            }
            "write" | "writeln" => {
                if self.cx.res.contains_key(&e.id) {
                    // Most of std's own writers take the text as a whole.
                    let sig = &self.cx.sigs[self.cx.res[&e.id].callee.sig];
                    self.flat = !sig.in_trait && sig.trait_name == "std::Write" && is_lib_line(self.cx.defs[self.cx.res[&e.id].callee.sig].line) && !["std::BufWriter", "std::Empty", "std::Sink"].contains(&sig.owner.as_str());
                    let pieces = match &args[1].kind {
                        ExprKind::Macro(_, f) => &f[0],
                        _ => &args[1],
                    };
                    if self.flat && self.breaks_off(pieces) {
                        // Only the trait's own way notices a Display that gives up halfway.
                        self.flat = false;
                        if let Some(id) = self.cx.under("std::Write", "write_fmt_pieces").first().copied() {
                            self.cx.res.get_mut(&e.id).unwrap().callee.sig = id;
                        }
                    }
                    return self.method(e, &args[0], "write_fmt", &args[1..].to_vec(), false);
                }
                let t = self.rv(&args[0]);
                let f = match &args[1].kind {
                    ExprKind::Macro(_, f) => f[0].clone(),
                    _ => args[1].clone(),
                };
                if self.asked || self.asks_capacity || self.streams && self.may_stop(&f) || self.breaks_off(&f) {
                    return format!("{}.write_fmt({})", atom(&t), self.arguments(&f));
                }
                format!("{}.write_fmt(\"{}\")", atom(&t), self.format_of(&f))
            }
            "panic" | "unreachable" | "todo" | "unimplemented" => {
                let lead = match name {
                    "unreachable" => "internal error: entered unreachable code",
                    "todo" => "not yet implemented",
                    "unimplemented" => "not implemented",
                    _ => "",
                };
                if let (true, ExprKind::Format(p)) = (self.asked, &args[0].kind) {
                    if p.iter().any(|p| p.arg.is_some()) {
                        let s = self.arguments(&args[0]);
                        let lead = if lead.is_empty() { String::new() } else { format!(", \"{}: \"", lead) };
                        return format!("{}raise(Rust::Panic, Rust::Heap.text({}{}))", self.sites.plant(), s, lead);
                    }
                }
                let s = self.format_of(&args[0]);
                let msg = if lead.is_empty() {
                    if s.is_empty() { "explicit panic".to_string() } else { s }
                } else if s.is_empty() {
                    lead.to_string()
                } else {
                    format!("{}: {}", lead, s)
                };
                format!("{}raise(Rust::Panic, {}\"{}\")", self.sites.plant(), thawed(&args[0], &msg), msg)
            }
            "assert" | "debug_assert" => {
                let c = self.rv(&args[0]);
                if args.len() == 2 {
                    return self.with_message(&args[1], &|m| format!("Rust.assert({}) {}", c, m));
                }
                format!("Rust.assert({})", c)
            }
            "assert_eq" | "assert_ne" | "debug_assert_eq" | "debug_assert_ne" => {
                if let (Ty::RefMut(_), Ty::RefMut(_), false) = (self.own_ty(&args[0]), self.own_ty(&args[1]), self.cx.low) {
                    self.wants_low = true;
                }
                self.compared(&self.own_ty(&args[0]));
                let a = self.rv(&args[0]);
                let b = if self.cx.is_pointer(&self.cx.types[args[0].id]) { self.coerced(&args[1]) } else { self.rv(&args[1]) };
                let f = if name.ends_with("_ne") { "assert_ne" } else { "assert_eq" };
                let there = if self.cx.low && is_word(&a) && is_word(&b) { self.eq_in_place(&args[0], &args[1]) } else { None };
                let b = match self.cx.calls.get(&e.id).cloned() {
                    _ if there.is_some() => format!("{}, ->(*) {{ {} }}", b, there.unwrap()),
                    Some(c) => {
                        let c = self.cx.close(&c);
                        format!("{}, ->(x, y) {{ {} }}", b, self.call_sig(&c, "x", &vec!["y".to_string()], &con("bool")))
                    }
                    None => match (self.items_eq(&self.own_ty(&args[0]), &self.own_ty(&args[1])), self.std_slot(&self.ty(&args[0]), "PartialEq", &self.ty(&args[1]))) {
                        (Some(eq), _) => format!("{}, ->(x, y) {{ Rust.same_items?(x, y, {}) }}", b, eq),
                        (_, Some(slot)) => format!("{}, ->(x, y) {{ x.{}(y) }}", b, slot),
                        _ if [0, 1].iter().all(|i| self.plainly_equal(&self.own_ty(&args[*i]))) => format!("{}, :==", b),
                        _ => b,
                    },
                };
                if args.len() > 2 {
                    return self.with_message(&args[2], &|m| format!("Rust.{}({}, {}) {}", f, a, b, m));
                }
                format!("Rust.{}({}, {})", f, a, b)
            }
            "asm" | "naked_asm" => die(e.line, "there is no assembler in Ruby"),
            _ => die(e.line, &format!("macro `{}!` is not supported", name)),
        }
    }
}
