// Calls of methods.
use super::*;

// What maps and sets can be asked with something that only looks like a key.
const LOOKUPS: [&str; 8] = ["get", "get_mut", "contains", "contains_key", "remove", "take", "get_key_value", "remove_entry"];

// A field, a parameter: nothing here says which iterator that is.
pub(super) fn has_no_source(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Ref(_, x) | ExprKind::Unary(_, x) => has_no_source(x),
        ExprKind::Path(_) | ExprKind::Field(_, _) => true,
        _ => false,
    }
}

// Iterators over hash tables are plain arrays here, but std does not vouch for their length.
pub(super) fn hint_of(owner: &str, name: &str) -> Option<&'static str> {
    let counted = ["iter", "iter_mut", "into_iter", "keys", "values", "values_mut", "into_keys", "into_values", "drain"];
    match owner {
        "HashMap" | "HashSet" if counted.contains(&name) => Some("(true)"),
        _ => None,
    }
}

// The Result inside a Poll or an Option.
pub(super) fn result_in(t: &Ty) -> Option<Vec<Ty>> {
    match t {
        Ty::Con(n, args) if n == "Result" => Some(args.clone()),
        Ty::Con(n, args) if n == "Poll" || n == "Option" => result_in(&args[0]),
        _ => None,
    }
}

// Might a closure given to this library function be called after that has returned?
pub(super) fn outlives(sig: &Sig, out: &Ty) -> bool {
    ["Iter", "JoinHandle", "Lazy"].contains(&con_name(out).as_str()) || sig.name.starts_with("spawn")
}

// A closure in last place becomes a block, unless the template says where it goes.
pub(super) fn takes_block(sig: &Sig, i: usize) -> bool {
    is_fn(&sig.params[i]) && !sig.rb.contains(&format!("${}", i + 1))
}

// Does this library function do anything with what the closure returns?
pub(super) fn wants_result(sig: &Sig, i: usize) -> bool {
    let gives = |t: &Ty| matches!(t, Ty::Fn(_, r) if !is_unit(r));
    let bounds = sig.bounds.iter().find(|b| con(&b.name) == sig.params[i] || Ty::Param(b.name.clone()) == sig.params[i]);
    gives(&sig.params[i]) || bounds.map(|b| b.bounds.iter().any(gives)).unwrap_or(false)
}

// What rustc makes part of the text around it: `format!("a{}", 5)` is `format!("a5")`.
pub(super) fn written_out(a: &Expr, spec: &str) -> Option<String> {
    let mut a = a;
    while let ExprKind::Ref(_, x) = &a.kind {
        a = x;
    }
    match &a.kind {
        ExprKind::Str(s) if spec.is_empty() => Some(s.clone()),
        ExprKind::Int(n, of) if spec.is_empty() && !of.starts_with('f') => {
            let s = int_value(n).to_string();
            if s == wrapped(int_value(n), if of.is_empty() { "i32" } else { of }) { Some(s) } else { None }
        }
        _ => None,
    }
}

pub(super) fn folded(pieces: &[Piece]) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    let mut lit = String::new();
    for p in pieces {
        lit.push_str(&p.lit);
        match (p.arg.as_ref().and_then(|a| written_out(a, &p.spec)), &p.arg) {
            (Some(s), _) => lit.push_str(&s),
            (_, Some(_)) => out.push(Piece { lit: std::mem::take(&mut lit), ..p.clone() }),
            _ => {}
        }
    }
    if !lit.is_empty() {
        out.push(Piece { lit, arg: None, spec: String::new(), spec_args: Vec::new() });
    }
    out
}

// What a map with keys of type `key` finds something borrowed from one by.
pub(super) fn as_key(s: &str, have: &Ty, key: &Ty) -> Option<String> {
    let have = con_name(have);
    if is_held(key) {
        return Some(format!("Rust::Held.new(Rust.deref({}))", s));
    }
    match con_name(key).as_str() {
        "Rc" if have != "Rc" => Some(format!("Rust::Rc.new({})", s)),
        "Cow" if have != "Cow" => Some(format!("Rust::Cow::Borrowed[{}]", s)),
        _ => None,
    }
}

// A list of `Cow<[T]>` or `Rc<[T]>` as one of lists.
pub(super) fn unwrapped(list: &str, t: &Ty) -> String {
    let inside = payload(t).first().map(|x| con_name(&strip(x))).unwrap_or_default();
    if inside == "Cow" || inside == "Rc" { format!("{}.map(&:v)", atom(list)) } else { list.to_string() }
}

pub(super) fn first_then(before: &str, call: String) -> String {
    if before.is_empty() { call } else { format!("({}{})", before, call) }
}

// What only borrows an iterator, so that `it.by_ref().any(..)` is `it.any(..)`.
pub(super) const ON_LOAN: [&str; 3] = ["any", "position", "rposition"];

impl Gen {
    // From what a method takes as `self` to the object that has the method: `Rc<Self>` is one step away, and one more if
    // that is a `&mut i32`.
    pub(super) fn inside_of(&mut self, s: String, c: &Callee) -> String {
        let mut steps = 0;
        let own = HashMap::from([("Self".to_string(), c.self_ty.clone())]);
        let to = self.cx.sigs[c.sig].self_ty.clone();
        let mut t = self.cx.sigs[c.sig].recv.clone().unwrap_or(unit());
        // (An impl for `&Rc<T>` has more of them, but that is the object.)
        while t != to {
            t = match &t {
                Ty::Ref(x) | Ty::RefMut(x) => *x.clone(),
                Ty::Con(n, args) if n == "Rc" || n == "Arc" => {
                    steps += 1;
                    args[0].clone()
                }
                t if unmark(t).is_some() => {
                    steps += is_held(&self.cx.exact(&subst(t, &own))) as usize;
                    unmark(t).unwrap()
                }
                _ => break,
            };
        }
        let mut s = format!("{}{}", s, ".v".repeat(steps.max(1)));
        let mut at = self.cx.exact(&c.self_ty);
        while let Ty::Ref(x) | Ty::RefMut(x) = &at {
            s = self.step(s, &at);
            at = *x.clone();
        }
        s
    }

    pub(super) fn receiver(&mut self, recv: &Expr, res: &Res, kind: SelfKind) -> String {
        let library = !self.cx.sigs[res.callee.sig].user;
        // Where `self` is may be asked in there, as a number, and that has a place in what `recv` is a part of.
        if !library && kind != SelfKind::Value && res.chain.len() == 1 && !res.to_iter && self.found.is_known("where") {
            if let Some(s) = self.linked(recv) {
                if kind == SelfKind::Mut {
                    self.mark_written(recv);
                }
                return s;
            }
        }
        let outer = std::mem::replace(&mut self.borrowing, library);
        let s = self.receiver_of(recv, res, kind);
        self.borrowing = outer;
        s
    }

    pub(super) fn receiver_of(&mut self, recv: &Expr, res: &Res, kind: SelfKind) -> String {
        let chain = &res.chain;
        let own = self.own_ty(recv);
        if kind == SelfKind::Mut {
            self.mark_written(recv);
        }
        let by_mut = kind == SelfKind::Mut && self.is_place(recv) || chain.len() > 1 && self.cx.is_mut(&chain[chain.len() - 2]);
        if res.to_iter && by_mut && self.steps_in_place(&chain[chain.len() - 1]) {
            // `r.next()` moves the range itself along.
            let cell = self.cell(recv, res);
            let items = self.iter_cell(&cell, &chain[chain.len() - 1]);
            return if kind == SelfKind::Value && self.own_ways && !is_range(&strip(&self.cx.full(&chain[chain.len() - 1]))) { format!("{}.lend", items) } else { items };
        }
        let mut s = if res.to_iter && !self.is_place(recv) && kind != SelfKind::Value {
            self.hold(recv)
        } else if chain.len() == 1 && kind == SelfKind::Value && matches!(res.recv, Ty::Ref(_)) && !matches!(self.cx.shallow(&chain[0]), Ty::Ref(_) | Ty::RefMut(_)) {
            self.hold(recv) // a method of `&T`, called on a T
        } else if chain.len() == 1 && kind == SelfKind::Value && matches!(res.recv, Ty::RefMut(_)) && !matches!(self.cx.shallow(&chain[0]), Ty::RefMut(_)) {
            self.mutref(recv)
        } else if kind == SelfKind::Value && (chain.len() == 1 || res.to_iter && chain[..chain.len() - 1].iter().all(|t| unboxed(&self.cx.exact(t)).is_some())) {
            self.val(recv)
        } else if kind == SelfKind::Mut && chain.len() == 1 && !is_any(&own) {
            self.mutref(recv)
        } else {
            self.hold(recv)
        };
        let outer = std::mem::replace(&mut self.writing, kind == SelfKind::Mut);
        s = self.follow(s, recv, &chain);
        self.writing = outer;
        let steps = self.opens(recv, res);
        if steps > 0 {
            s = format!("{}{}", atom(&s), ".v".repeat(steps));
        }
        let lent = chain.iter().any(|t| self.cx.is_mut(t));
        if lent && kind == SelfKind::Value && self.lends_iters() && is_con(&self.cx.full(&chain[chain.len() - 1]), "Iter") {
            // Whoever gets this may drop it, or make a list of its memory, but it is only on loan.
            return format!("{}.lend", atom(&s));
        }
        if res.to_iter {
            let t = self.cx.full(&chain[chain.len() - 1]);
            let t = if chain.len() == 1 { own } else { t };
            s = self.to_iter(&s, &t);
            if !lent && !self.unseen_ways.is_empty() && !chain.iter().any(|t| unboxed(&self.cx.exact(t)).is_some()) {
                let name = self.cx.sigs[res.callee.sig].name.clone();
                if name != "by_ref" {
                    self.refuse_unseen(&t, &name, recv.line);
                }
            }
            if !lent && self.own_ways {
                if let Some(place) = chain.iter().map(|t| self.cx.exact(t)).find(|t| unboxed(t).is_some()) {
                    s = self.housed(s, &place);
                }
            }
            if lent && kind == SelfKind::Value && (self.needs_drop(&t) || self.own_ways) && self.cx.has_impl(&strip(&t), "Iterator") && !s.contains(".lend") {
                // `self.for_each(drop)` in a `&mut self` method: the same, for an iterator of the program's own.
                return format!("{}.lend", s);
            }
        }
        s
    }

    // The `&self` for a method whose Self is a reference itself. If those are places, that is one and not what is there.
    fn lent(&mut self, recv: &Expr, res: &Res) -> String {
        let chain = &res.chain;
        let own = self.cx.exact(&chain[chain.len() - 1]);
        if self.opens(recv, res) > 0 && self.is_placed(&self.cx.exact(&res.callee.self_ty)) {
            return self.cell(recv, res);
        }
        if self.is_placed(&own) {
            if chain.len() == 1 {
                return format!("{}.cell", self.place(recv, false));
            }
            let upto = chain[..chain.len() - 1].to_vec();
            let (before, boxes) = self.stops(&self.own_ty(recv), &upto).pop().unwrap();
            let before = if boxes > 0 { unboxed(&before).unwrap() } else { before };
            if self.opens(recv, res) == 0 {
                self.hand_on_self(recv);
                let s = self.hold(recv);
                let s = format!("{}{}", self.follow(s, recv, &upto), ".v".repeat(boxes));
                if matches!(before, Ty::Ref(_) | Ty::RefMut(_)) {
                    return s;
                }
                let ty = self.type_ref(&own);
                return format!("{}.cell", self.behind(s, &before, &own, &ty, false));
            }
        }
        self.receiver(recv, res, SelfKind::Shared)
    }

    // Is this a method of what is in the Box? Then this many steps are missing in the chain.
    fn opens(&self, recv: &Expr, res: &Res) -> usize {
        let sig = &self.cx.sigs[res.callee.sig];
        if !self.cx.holds_boxes || !sig.user && (sig.owner == "Box" || ["clone", "into", "try_into"].contains(&sig.name.as_str())) {
            return 0;
        }
        let own = if sig.user { &res.callee.self_ty } else { &res.recv };
        let at = self.stops(&self.own_ty(recv), &res.chain);
        let own = self.cx.exact(own);
        held_layers(&at[at.len() - 1].0).saturating_sub(held_layers(unpinned(&own)))
    }

    fn cell(&mut self, recv: &Expr, res: &Res) -> String {
        let steps = self.opens(recv, res);
        if steps == 0 {
            return self.cell_at(recv, &res.chain);
        }
        let s = self.hold(recv);
        let by_mut = self.cx.sigs[res.callee.sig].self_kind == SelfKind::Mut;
        let outer = std::mem::replace(&mut self.writing, by_mut);
        let s = self.follow(s, recv, &res.chain);
        self.writing = outer;
        format!("{}{}", s, ".v".repeat(steps - 1))
    }

    // The cell a value-typed receiver lives in, for `&mut self` methods.
    pub(super) fn cell_at(&mut self, recv: &Expr, chain: &Vec<Ty>) -> String {
        if chain.len() == 1 {
            return self.mutref(recv);
        }
        let s = self.hold(recv);
        let mut upto = chain.clone();
        upto.pop();
        let outer = std::mem::replace(&mut self.writing, true);
        let s = self.follow(s, recv, &upto);
        self.writing = outer;
        // `slot.take()`, where slot is a guard of the program's own: its deref_mut has the cell.
        let holder = self.cx.full(&upto[upto.len() - 1]);
        if self.cx.is_user(&con_name(&holder)) && matches!(&holder, Ty::Con(_, _)) {
            if let Some(c) = self.cx.callee(&holder, "deref_mut", &Vec::new()) {
                let t = self.cx.lent(&chain[chain.len() - 1]);
                let twin = self.twin(&s, &c, &t);
                return twin.strip_suffix(".v").unwrap_or(&twin).to_string();
            }
        }
        if is_con(&holder, "ManuallyDrop") {
            return format!("{}.ref_at(0)", atom(&s)); // a struct around it, in Ruby
        }
        s
    }

    // Renders the arguments of a library call; a trailing closure becomes a block.
    pub(super) fn with_text(&mut self, sig: &Sig, c: &Callee, recv: &str, vals: &Vec<String>, out: &Ty, block: &str) -> String {
        self.filling = Some(c.clone());
        let mut call = self.fill(sig, recv, c, vals, out);
        match vals.last() {
            Some(f) if block.is_empty() => call.push_str(&format!("({})", f)),
            _ => call.push_str(block),
        }
        call
    }

    // A call that consumes its closure, and with it whatever that owns: what goes before it, and the closure.
    fn used_by_call(&mut self, block: &str, recv: &mut String, vals: &mut Vec<String>, rb: &str) -> (String, String) {
        let used_up = block[1..].to_string();
        // `this.get().unwrap_or_else(|e| drop(this))`: the closure takes `this` only after its use.
        // And it is not there yet if what comes before it panics. (But a place has to stay one.)
        let taken: Vec<&str> = used_up.split(".moved(").skip(1).filter_map(|t| t.split(',').next()).collect();
        let runs = |s: &String| s.contains('(') && !rb.contains("$M") && !rb.starts_with("$0 =");
        let first = taken.iter().any(|n| mentions(recv, n) || vals.iter().any(|v| mentions(v, n))) || runs(recv) || vals.iter().any(runs);
        let mut before = String::new();
        for text in std::iter::once(recv).chain(vals).filter(|text| first && !is_word(text)) {
            let t = self.temp();
            before.push_str(&format!("{} = {}; ", t, text));
            *text = t;
        }
        (before, used_up)
    }

    pub(super) fn with_block(&mut self, c: &Callee, recv: &str, args: &Vec<Expr>, out: &Ty) -> String {
        let sig = self.cx.sigs[c.sig].clone();
        let item = payload(out).first().cloned();
        if let (true, Some(t)) = (sig.owner == "Iter" && (sig.name == "cloned" || sig.name == "copied"), &item) {
            let place = crate::places::clone_place(&self.cx.exact(t));
            if place == Some("") {
                return format!("{}.cloned_cells{}", atom(recv), self.dup_block(t));
            }
            if place.is_some() {
                return format!("{}.cloned{}", atom(recv), self.dup_block_at(t, ""));
            }
            match self.dup_parts(t).as_deref() {
                Some("false") => return recv.to_string(),
                Some(_) => return format!("{}.map{}", atom(recv), self.dup_block(t)),
                None => {}
            }
        }
        let mark = self.drop_mark();
        let mut vals = Vec::new();
        let mut block = String::new();
        let mut in_parens = false;
        for (i, a) in args.iter().enumerate() {
            if takes_block(&sig, i) && i == args.len() - 1 {
                // Where the result goes anywhere, a closure without one has to say so.
                let hollow = wants_result(&sig, i) && self.is_procedure(a);
                self.outlived = outlives(&sig, out);
                let (inside, text) = self.block_arg(a, hollow);
                if sig.owner == "Iter" && is_con(out, "Iter") && inside && self.owns_code(a, &text[1..]) {
                    self.found.want("held closures".to_string());
                }
                in_parens = inside;
                block = text;
            } else if is_con(&sig.params[i], "Range") && !sig.owner.starts_with("BTree") {
                if !cuts(&self.ty(a)) {
                    let k = self.val(a);
                    vals.push(k);
                    continue;
                }
                let k = self.slice_range(a);
                let (have, want) = (self.own_ty(a), sig.params[i].clone());
                let k = self.coerce(k, &have, &want);
                vals.push(strip_parens(&k).to_string());
            } else if is_con(&sig.params[i], "Pattern") && matches!(self.own_ty(a), Ty::Ref(x) | Ty::RefMut(x) if matches!(*x, Ty::Ref(_) | Ty::RefMut(_))) {
                let k = self.rv(a); // a `&&str` may know its place
                vals.push(k);
            } else if self.cx.low && i == 0 && !sig.user && LOOKUPS.contains(&sig.name.as_str()) {
                // What to look for: a String knows nothing of places to compare itself with.
                let k = self.kept_val(a);
                let t = self.cx.expect.get(&a.id).map_or_else(|| self.own_ty(a), |t| self.cx.full(t));
                let place = matches!(&t, Ty::Ref(x) if matches!(**x, Ty::Ref(_)));
                vals.push(if place { self.step(k, &t) } else { k });
            } else {
                vals.push(self.kept_val(a));
            }
        }
        if vals.len() > 1 {
            vals = self.guarded(&args.iter().take(vals.len()).collect(), vals, mark);
        }
        if !sig.user && sig.owner == "tuple" && sig.name == "extend" {
            // A part of the program's own gets its items one at a time.
            let item = self.cx.item_of(&self.cx.types[args[0].id]).map(|t| self.cx.full(&t));
            let to = strip(&self.cx.full(&c.self_ty));
            if let Some(how) = item.and_then(|item| self.extenders(&to, &strip(&item))) {
                return format!("Rust.extend_all({}, {}, {})", recv, vals[0], how);
            }
        }
        if !sig.user && args.len() == 1 && sig.name == "extend" {
            vals[0] = self.own_items(vals[0].clone(), &args[0], &c.self_ty);
            if sig.owner == "LinkedList" && (self.own_iters || self.any_drop && self.needs_drop(&strip(&self.cx.full(&c.self_ty)))) {
                vals[0] = format!("Rust.iter({}).linked", strip_parens(&vals[0]));
            }
        }
        if !sig.user && args.len() == 1 && sig.name == "copy_from_slice" {
            let whole = strip(&self.cx.full(&c.self_ty));
            if self.cx.item_of(&whole).is_some_and(|own| !scalar(&self.cx.full(&own))) {
                vals[0] = self.dup_with(&vals[0], &whole, "deep_dup");
            }
        }
        // These clone what they are given.
        let many = match sig.name.as_str() {
            "resize" | "fill" => payload(&strip(&self.cx.full(&c.self_ty))).first().cloned(),
            _ => None,
        };
        if let Some(t) = many {
            block = self.dup_block_at(&t, match (sig.name.as_str(), sig.owner.as_str()) {
                ("fill", _) => "core/src/slice/specialize.rs:12:20",
                (_, "Vec") if !is_con(&strip(&self.cx.full(&c.self_ty)), "VecDeque") => "alloc/src/vec/spec_extend_with.rs:39:44",
                _ => "core/src/iter/sources/repeat_n.rs:125:37",
            });
        }
        // What is given a closure is the last to have it, unless that is a borrowed one.
        let by_name = args.iter().zip(&vals).position(|(a, v)| sig.params.iter().any(|p| is_con(p, "Pattern")) && self.owns_code(a, v));
        let ends = in_parens && args.last().is_some_and(|a| self.owns_code(a, &block[1..]));
        self.owning_iters = self.owning_iters || ends && (sig.owner == "Iter" || sig.owner == "iter");
        if by_name.is_none() && !ends {
            return self.call_text(sig, c, recv, vals, out, block, in_parens);
        }
        let mut recv = recv.to_string();
        let f = free_name("f", &format!("{} {}", recv, vals.join(" ")));
        let mut closure = by_name.map_or_else(|| std::mem::replace(&mut block, format!("&{}", f)), |at| format!("&{}", std::mem::replace(&mut vals[at], f.clone())));
        if is_con(out, "Iter") {
            // Most iterators end their closures themselves.
            if ends && (sig.owner == "Iter" || sig.owner == "iter") {
                return self.call_text(sig, c, &recv, vals, out, closure, in_parens);
            }
            let (before, closure) = self.used_by_call(&closure, &mut recv, &mut vals, &sig.rb);
            let call = self.call_text(sig, c, &recv, vals, out, block, in_parens);
            return first_then(&before, format!("{}.then {{ |{}| {}.keeping({}) }}", atom(&closure), f, call, f));
        }
        if ["JoinHandle", "Lazy"].contains(&con_name(out).as_str()) || sig.name.starts_with("spawn") || sig.name == "scope" {
            return self.call_text(sig, c, &recv, vals, out, closure, in_parens);
        }
        let before;
        (before, closure) = self.used_by_call(&closure, &mut recv, &mut vals, &sig.rb);
        let call = self.call_text(sig, c, &recv, vals, out, block, in_parens);
        first_then(&before, format!("Rust.using({}) {{ |{}| {} }}", closure, f, call))
    }

    // Is this the last of a closure that may own something? (`text` is what it was written as.)
    pub(super) fn owns_code(&self, e: &Expr, text: &str) -> bool {
        // (A function, or a closure written out for one, has nothing.)
        let function = matches!(&e.kind, ExprKind::Path(p) if self.variable(p).is_none());
        let given = !function && !is_word(text) && !text.ends_with(".method(:call)") && matches!(self.own_ty(e), Ty::Fn(_, _)) && !is_mark(&self.exact_ty(e), "fnptr");
        self.any_drop && if let ExprKind::Closure(_, _, _) = &e.kind { text.contains("Rust.owning(") } else { given }
    }

    fn call_text(&mut self, sig: Rc<Sig>, c: &Callee, recv: &str, vals: Vec<String>, out: &Ty, block: String, in_parens: bool) -> String {
        let all: Vec<String> = Some(recv.to_string()).into_iter().chain(vals.iter().cloned()).collect();
        if let Some(s) = self.staying(&sig.clone(), c, all, &mut |g, all| g.call_text(sig.clone(), c, &all[0], all[1..].to_vec(), out, block.clone(), in_parens)) {
            return s;
        }
        let (mut vals, mut block, recv) = (vals, block, recv.to_string());
        if in_parens {
            vals.push(block);
            block = String::new();
        }
        let shown = con_name(&c.self_ty);
        let mut sig = sig;
        // An array half made is dropped again.
        if (sig.owner == "Array" && sig.name == "map" || sig.owner == "array" && sig.name == "from_fn") && self.any_drop {
            let made = payload(out)[0].clone();
            let taken = if sig.name == "map" { payload(&self.cx.full(&c.self_ty))[0].clone() } else { unit() };
            if self.needs_drop(&made) || self.needs_drop(&taken) {
                let from = if sig.name == "map" { self.owning("$0.iter".to_string(), &con1("Iter", taken)) } else { "(0...$N).iter".to_string() };
                sig = Rc::new(Sig { rb: format!("{}.map", from), ..(*sig).clone() });
                let whole = self.with_text(&sig, c, &recv, &vals, out, &block);
                return format!("{}.to_a", self.owning(whole, &con1("Iter", made)));
            }
        }
        if sig.rb.is_empty() && shown == "f32" {
            let list: Vec<String> = (1..=vals.len()).map(|i| format!("${}", i)).collect();
            let rb = if list.is_empty() { format!("$0.{}", sig.name) } else { format!("$0.{}({})", sig.name, list.join(", ")) };
            sig = Rc::new(Sig { rb, ..(*sig).clone() });
        }
        if sig.rb.is_empty() {
            let list = if vals.is_empty() { String::new() } else { format!("({})", vals.join(", ")) };
            let call = format!("{}.{}{}{}", atom(&recv), sig.name, list, block);
            return call;
        }
        self.filling = Some(c.clone());
        let mut head = self.fill(&sig, &recv, c, &vals, out);
        if in_parens {
            let last = &vals[vals.len() - 1];
            head = if head.ends_with(')') && !head.contains(last.as_str()) && sig.rb.ends_with(')') && !sig.rb.starts_with('(') {
                format!("{}, {})", &head[..head.len() - 1], last)
            } else {
                format!("{}({})", head, last)
            };
        }
        format!("{}{}", head, block)
    }

    pub(super) fn method(&mut self, e: &Expr, recv: &Expr, name: &str, args: &Vec<Expr>, elide: bool) -> String {
        if name == "take" && args.is_empty() && !self.is_own_method(e) && matches!(self.own_ty(recv), Ty::Con(n, _) if n == "Option") {
            let place = Expr { id: recv.id, line: recv.line, kind: ExprKind::Ref(true, Box::new(recv.clone())) };
            if let Some(s) = self.trade_places(name, &vec![place]) {
                return s;
            }
        }
        let s = self.method_call(e, recv, name, args, elide);
        if let (Some(text), "as_ref") = (s.strip_suffix(".bytes"), name) {
            return format!("{}.lent_bytes", text);
        }
        if let (Some(text), "as_ref") = (s.strip_prefix("Rust.bytes_of"), name) {
            if strip_parens(text) != text {
                return format!("Rust.lent_bytes_of{}", text);
            }
        }
        if name.starts_with("or_") {
            return self.without_entry(e, s);
        }
        if self.cx.low && name == "get" && args.len() == 1 && !self.is_own_method(e) {
            return self.get_linked(recv, args, s);
        }
        self.without_option(recv, name, args, s)
    }

    // A method that is written in Rust: the program's, a crate's, or one of src/std.
    fn user_method(&mut self, recv: &Expr, args: &Vec<Expr>, res: &Res, sig: &Sig, out: &Ty) -> String {
        let callee = &res.callee;
        if let (true, [other]) = (self.may_take_place(callee), &args[..]) {
            if let Some(s) = self.eq_in_place(recv, other) {
                return s;
            }
        }
        match sig.self_kind {
            _ if sig.recv.is_some() || self.by_box(callee) => {}
            SelfKind::Value => self.lend_copies(callee, &std::iter::once(recv).chain(args).collect::<Vec<_>>(), None),
            SelfKind::Mut => self.lend_copies(callee, &args.iter().collect::<Vec<_>>(), Some(recv)),
            _ if args.iter().any(|a| self.is_copied(a)) && !self.may_change(recv) => self.lend_copies(callee, &args.iter().collect::<Vec<_>>(), None),
            _ => {}
        }
        if sig.recv.is_some() || self.by_box(callee) {
            // self: Rc<Self>
            let mut me = if matches!(sig.recv, Some(Ty::Ref(_))) { self.hold(recv) } else { self.val(recv) };
            // `self: Box<Self>` of a T, called on a Box of a Box.
            if self.by_box(callee) {
                me.push_str(&".v".repeat(self.opens(recv, res).saturating_sub(1)));
            }
            // `held.enumerate()` with a ManuallyDrop<Arc<Self>>.
            let mut at = strip(&self.cx.full(&res.chain[0]));
            while is_con(&at, "ManuallyDrop") {
                me = format!("{}.v", atom(&me));
                at = strip(&payload(&at)[0]);
            }
            let tmp = self.temp();
            let mut vals = vec![tmp.clone()];
            vals.extend(self.vals(args));
            let object = self.inside_of(format!("({} = {})", tmp, me), callee);
            return self.call_sig(callee, &object, &vals, out);
        }
        if self.takes_cell(callee) {
            let own = matches!(behind_refs(&self.exact_ty(recv)), Ty::RefMut(_));
            let me = if sig.self_kind == SelfKind::Shared {
                self.lent(recv, res)
            } else if own {
                self.val(recv)
            } else {
                self.mutref(recv)
            };
            let mut vals = self.vals(args);
            let given = vals.join(" ");
            let (x, me2) = (free_name("x", &given), free_name("me", &given));
            vals.insert(0, me2.clone());
            return format!("{}({}) {{ |{}, {}| {} }}", crate::program::on(callee), me, x, me2, self.call_sig(callee, &x, &vals, out));
        }
        if self.uses_me(callee) {
            let cell = self.cell(recv, res);
            let mut vals = Vec::new();
            if is_word(&cell) && !self.nested_cells(callee) {
                vals.push(cell.clone());
                vals.extend(self.vals(args));
                return self.call_sig(callee, &format!("{}.v", cell), &vals, out);
            }
            let given = self.vals(args);
            let (x, me) = (free_name("x", &given.join(" ")), free_name("me", &given.join(" ")));
            vals.push(me.clone());
            vals.extend(given);
            return format!("{}({}) {{ |{}, {}| {} }}", crate::program::on(callee), cell, x, me, self.call_sig(callee, &x, &vals, out));
        }
        let mark = self.drop_mark();
        let r = if sig.self_kind == SelfKind::Shared && self.cx.low && !self.cell_types(&self.cx.exact(&callee.self_ty)).is_empty() { self.lent(recv, res) } else { self.receiver(recv, res, sig.self_kind) };
        if sig.self_kind == SelfKind::Value && res.chain.len() == 1 && !args.is_empty() {
            let mut texts = vec![r];
            for a in args {
                let v = self.kept_val(a);
                texts.push(v);
            }
            let mut texts = self.guarded(&std::iter::once(recv).chain(args).collect(), texts, mark);
            let r = texts.remove(0);
            return self.call_sig(callee, &r, &texts, out);
        }
        let vals = self.vals(args);
        self.call_sig(callee, &r, &vals, out)
    }

    pub(super) fn method_call(&mut self, e: &Expr, recv: &Expr, name: &str, args: &Vec<Expr>, elide: bool) -> String {
        if let Some(place) = self.cx.derefs.get(&e.id).cloned() {
            if let ExprKind::Call(_, _) = &place.kind {
                return self.expr(&place);
            }
            if let Some(at) = self.places.get(&e.id).copied() {
                self.places.insert(place.id, at);
            }
            return self.expr(&Expr { id: e.id, line: e.line, kind: ExprKind::Ref(name.ends_with("_mut"), Box::new(place)) });
        }
        let mut res = self.cx.res[&e.id].clone();
        res.callee = self.cx.close(&res.callee);
        // What a Pin of a Pin has by that name is one step of a reborrow, as `as_mut` is.
        let name = if name == "as_deref_mut" && self.cx.sigs[res.callee.sig].owner == "Any" { "as_mut" } else { name };
        if self.unchecked != self.release {
            // #[rustc_inherit_overflow_checks]: this crate has other ideas of overflow than the program.
            let otherwise = self.cx.lookup(&res.recv, &format!("{}_otherwise", name));
            res.callee.sig = otherwise.first().copied().unwrap_or(res.callee.sig);
        }
        let mut sig = self.cx.sigs[res.callee.sig].clone();
        let recv_ty = self.cx.full(&res.recv);
        if !sig.user && !args.is_empty() {
            self.tell_closure(name, recv, args);
        }
        if ["eq", "ne", "cmp", "partial_cmp", "hash", "contains", "contains_key", "insert", "get", "dedup", "starts_with", "ends_with"].contains(&name) {
            self.compared(&recv_ty);
        }
        let rname = con_name(&recv_ty);
        let out = self.own_ty(e);
        let by_mut = sig.self_kind == SelfKind::Mut;
        let keyed = ["HashMap", "BTreeMap", "HashSet", "BTreeSet"].contains(&rname.as_str());
        if !sig.user && keyed && args.len() == 1 && LOOKUPS.contains(&name) {
            // `Rc<str>: Borrow<str>`: a map with such keys can be asked about a str.
            let key = payload(&recv_ty)[0].clone();
            if ["Rc", "Cow"].contains(&con_name(&key).as_str()) {
                self.cx.expect.insert(args[0].id, ref_to(key));
            }
        }
        if name == "into" && !sig.user && self.is_copied(recv) {
            // `x.into()` is `Of::from(x)`, see `convert`.
            let (from, to) = (peel(&self.own_ty(recv)), peel(&self.own_ty(e)));
            if self.cx.in_rust(&con_name(&to)) && show(&from) != show(&to) {
                if let Some(c) = self.cx.callee(&to, "from", &vec![from]) {
                    self.lend_copies(&c, &[recv], None);
                }
            }
        }
        if sig.user {
            if name == "by_ref" && sig.trait_name.starts_with("std::") && matches!(&out, Ty::RefMut(x) if is_boxed_dyn(x)) {
                // The Box has these methods, too, and this gives a `&mut` to that.
                return if matches!(self.own_ty(recv), Ty::RefMut(x) if is_boxed_dyn(&x)) { self.hold(recv) } else { self.cell(recv, &res) };
            }
            let made = self.user_method(recv, args, &res, &sig, &out);
            let boxes = if name == "clone" && is_held(&out) { self.opens(recv, &res) } else { 0 };
            return (0..boxes).fold(made, |s, _| self.boxed_up(s, &out));
        }
        // From here on it is one of std's.
        if has_mut(&out) {
            self.poke(&recv_ty);
        }
        let mut wants_ref = false;
        if let Some(t) = self.cx.mut_inner.get(&e.id) {
            wants_ref = self.kind(&self.cx.lent(t)) != Kind::InPlace;
        }
        let mut name = name;
        let twin = match name {
            "as_ref" => "as_mut".to_string(),
            "get_or_init" => "get_mut_or_init".to_string(),
            _ => format!("{}_mut", name),
        };
        let mut only_reads = false; // no reason to call a `deref_mut` on the way
        // The keys of a map have no place, so it is up to the values.
        let map = strip(&recv_ty);
        let wanted = match &map {
            Ty::Con(n, args) if n == "HashMap" || n == "BTreeMap" => self.is_placed(&args[1]),
            _ => !is_con(&out, "*ptr") && self.wants_cell(&out),
        };
        let cuts = has_slice(&out) || ["first_chunk", "last_chunk", "array_windows"].contains(&name) && !sig.user;
        if self.cx.low && wanted && sig.owner == "BinaryHeap" && ["iter", "peek"].contains(&name) {
            let r = self.receiver(recv, &res, SelfKind::Shared);
            return format!("{}.a.{}", atom(&r), if name == "iter" { "iter_mut_ref" } else { "first_mut_ref" });
        }
        if self.cx.low && sig.self_kind == SelfKind::Shared && (wanted || cuts) {
            // References that know their place come from the methods that hand out `&mut`.
            let id = self.cx.lookup(&recv_ty, &twin).into_iter().find(|i| !self.cx.sigs[*i].user && self.cx.sigs[*i].owner != "Any");
            if let Some(id) = id.filter(|_| wanted || self.found.is_known("[]")) {
                res.callee.sig = id;
                sig = self.cx.sigs[id].clone();
                name = &twin;
                wants_ref = wanted;
                only_reads = true;
                let holder = strip(&recv_ty);
                if wants_ref && self.kind(&holder) == Kind::Value && res.chain.len() > 1 && !self.is_placed(&holder) {
                    // `x.as_ref()` for an `x: &Option<u64>`: where the u64 is, only an x that knows its place can say.
                    self.place_type(&holder);
                }
                if wants_ref {
                    self.hand_on_self(recv);
                }
            }
        }
        if wants_ref && name == "into_iter" {
            name = "iter_mut";
        }
        let by_mut = by_mut || sig.self_kind == SelfKind::Mut;
        if (name == "clone" || name == "cycle") && self.holds_code(&recv_ty) {
            self.clones_code = true;
        }
        if name == "clone" || name == "to_owned" {
            if is_held(&out) {
                let mut r = self.hold(recv);
                let mut t = self.own_ty(recv);
                while let Ty::Ref(x) | Ty::RefMut(x) = &t {
                    r = self.step(r, &t);
                    t = *x.clone();
                }
                let parts = self.dup_parts(&out);
                return parts.map_or_else(|| format!("{}.deep_dup", atom(&r)), |parts| self.dup_text(&r, &parts, "deep_dup"));
            }
            if let Ty::Ref(_) = &recv_ty {
                // What a `&mut &str` leads to now, and not the place.
                let mut r = self.hold(recv);
                let mut t = self.own_ty(recv);
                if res.chain.len() > 1 && !is_borrow(&t) {
                    // What a `P<&str>` leads to, if all that is known is that its Target has a Clone.
                    return self.follow(r, recv, &res.chain);
                }
                while let Ty::Ref(x) | Ty::RefMut(x) = &t {
                    if t == recv_ty {
                        break;
                    }
                    r = self.step(r, &t);
                    t = *x.clone();
                }
                return r;
            }
            let of = strip(&self.own_ty(recv));
            if let Some(own) = self.own_to_owned(&of) {
                let r = self.rv(recv);
                // What is owned is borrowed for that.
                let owned = self.cx.project(&strip(&payload(&of)[0]), "Owned", None).map(|t| self.cx.full(&t));
                let lends = owned.and_then(|t| self.cx.callee(&t, "borrow", &Vec::new())).map(|c| format!("{}.", self.name_ref(&c))).unwrap_or_default();
                return format!("Rust::Cow.clone({}) {{ |x| x.{}{} }}", strip_parens(&r), lends, own);
            }
        }
        if sig.owner == "Iter" && ["eq", "ne", "partial_cmp", "lt", "le", "gt", "ge"].contains(&name) && args.len() == 1 {
            let (mine, theirs) = (self.cx.item_of(&recv_ty), self.cx.item_of(&self.own_ty(&args[0])));
            if let (Some(a), Some(b)) = (mine, theirs) {
                let (whole_a, whole_b) = (self.cx.full(&a), self.cx.full(&b));
                let (a, b) = (strip(&whole_a), strip(&whole_b));
                if show(&a) != show(&b) && self.cx.is_user(&con_name(&a)) || self.eq_by_ref && show(&whole_a) != show(&whole_b) && self.differ(&whole_a, &whole_b).is_some() {
                    let same = if name == "eq" || name == "ne" { self.differ(&whole_a, &whole_b) } else { None };
                    if let (Some(same), false) = (&same, self.comparing == e.id + 1) {
                        let outer = std::mem::replace(&mut self.comparing, e.id + 1);
                        let call = self.method_call(e, recv, name, args, elide);
                        self.comparing = outer;
                        if let Some(call) = call.strip_suffix(')') {
                            return format!("{}, {})", call, same);
                        }
                    }
                    if same.is_none() || self.comparing != e.id + 1 {
                        die(e.line, &format!("comparing iterators over `{}` and `{}` is not supported", show(&a), show(&b)));
                    }
                }
            }
        }
        if sig.owner == "RefCell" && (name == "borrow" || name == "borrow_mut") {
            let r = self.receiver(recv, &res, SelfKind::Shared);
            return format!("{}.{}{}", atom(&r), name, if elide { "" } else { "!" });
        }
        if name.starts_with("as_deref") && (sig.owner == "Option" || sig.owner == "Result") {
            let of = payload(&self.cx.full(&res.recv))[0].clone();
            if is_held(&of) {
                let r = self.receiver(recv, &res, SelfKind::Shared);
                return if name == "as_deref_mut" || self.wants_cell(&out) { r } else { format!("{}.map(&:v)", atom(&r)) };
            }
            let from = strip(&of);
            if name == "as_deref" && (is_guard(&con_name(&from)) || ["Rc", "Cow", "Lazy", "ManuallyDrop"].contains(&con_name(&from).as_str())) {
                let r = self.receiver(recv, &res, SelfKind::Shared);
                let inner = self.cx.full(&payload(&from)[0]);
                return if is_con(&from, "Rc") && self.is_placed(&inner) { format!("{}.map {{ |x| Rust.rc_ptr(x, {}).cell }}", atom(&r), self.type_ref(&inner)) } else { format!("{}.map(&:v)", atom(&r)) };
            }
            let by = if name == "as_deref" { "deref" } else { "deref_mut" };
            if self.cx.is_user(&con_name(&from)) && self.cx.has_impl(&from, "Deref") {
                let Some(c) = self.cx.callee(&from, by, &Vec::new()) else { die(self.line, &format!("no `{}` on `{}`", by, show(&from))) };
                if self.uses_me(&c) {
                    die(self.line, &format!("`{}` of `{}` is not supported", name, show(&from)));
                }
                let r = self.receiver(recv, &res, SelfKind::Shared);
                return format!("{}.map(&:{})", atom(&r), self.name_ref(&c));
            }
        }
        if (name == "as_mut" || name == "as_deref_mut") && sig.owner == "Result" {
            // Each side has its own kind: a String is its own reference, a number needs a cell.
            let sides = payload(&self.cx.full(&res.recv));
            let held = name == "as_deref_mut" && (matches!(self.cx.own(&sides[0]), Ty::RefMut(_)) || is_guard(&con_name(&sides[0])));
            let (ok, err) = (!held && self.kind(&sides[0]) != Kind::InPlace, self.kind(&sides[1]) != Kind::InPlace);
            if ok != err {
                let outer = std::mem::replace(&mut self.borrowing, true);
                let cell = self.cell(recv, &res);
                self.borrowing = outer;
                return format!("{}.as_mut_{}", atom(&cell), if ok { "ok" } else { "err" });
            }
            if !ok {
                return self.receiver(recv, &res, SelfKind::Shared);
            }
        }
        if is_any(&strip(&recv_ty)) && !sig.user {
            if wants_ref && ["as_mut", "deref_mut", "borrow_mut"].contains(&name) {
                // Of a `Box<Box<dyn Tr>>`: they are one. (And a `&mut` or a Pin of one is that cell.)
                return if matches!(self.own_ty(recv), Ty::RefMut(x) if is_boxed_dyn(&x)) { self.hold(recv) } else { self.cell(recv, &res) };
            }
            if name == "clone_from" {
                let r = self.cell(recv, &res);
                let from = self.val(&args[0]);
                let copy = self.dup_with(&from, &recv_ty, "deep_dup");
                return if self.needs_drop(&recv_ty) { format!("Rust.reset({}, {})", r, copy) } else { format!("{}.v = {}", atom(&r), copy) };
            }
        }
        let r = if (name == "as_mut" || name == "as_deref_mut") && !wants_ref && sig.owner != "*ptr" && sig.owner != "NonNull" && !(is_dyn(&strip(&self.cx.full(&res.recv))) && !is_dyn(&strip(&out))) {
            // A `deref_mut` of the program's on the way there is called, and may do something.
            self.mark_written(recv);
            let own = res.chain[..res.chain.len() - 1].iter().any(|t| self.cx.is_user(&con_name(&strip(&self.cx.full(t)))));
            return self.receiver(recv, &res, if own { SelfKind::Mut } else { SelfKind::Shared });
        } else if by_mut && self.kind(&recv_ty) == Kind::Value && !res.to_iter {
            let outer = std::mem::replace(&mut self.borrowing, true);
            let cell = self.cell(recv, &res);
            self.borrowing = outer;
            cell
        } else {
            // (`as_mut` of a Pin gives what is in it, but asks for the place of the Pin.)
            let again = name == "as_mut" && sig.name == "get_mut" && res.chain.len() > 1;
            self.receiver(recv, &res, if only_reads { SelfKind::Shared } else if again { SelfKind::Mut } else { sig.self_kind })
        };
        let r = self.part_with_place(recv, &sig, &recv_ty).unwrap_or(r);
        let fixed = if self.cx.low && (name == "as_ptr" || name == "as_ptr_range") { crate::memory::literal_bytes(recv) } else { None };
        let r = fixed.unwrap_or(r);
        let given = self.any_drop && INSTEAD.contains(&name) && ["Option", "Result"].contains(&sig.owner.as_str());
        let consumes = self.destructors && match sig.owner.as_str() {
            "Iter" => ["fold", "rfold", "chain", "zip", "take", "skip", "step_by", "scan"].contains(&name),
            "Option" | "Result" => ["expect", "expect_err"].contains(&name),
            "Any" => ["max", "min", "clamp"].contains(&name),
            _ => false,
        };
        let owned = if given || consumes { self.own_ty(recv) } else { unit() };
        let r = if (given || consumes && !args.is_empty()) && !is_closure(&args[0]) && res.chain.len() == 1 && args.iter().any(|a| !is_closure(a) && may_quit(a, &self.risky)) && self.needs_drop(&owned) {
            // It waits like any operand while the argument may still panic or return.
            let tmp = self.temp();
            self.on_exit(&tmp, &owned);
            self.operands.insert(tmp.clone());
            let last = args.iter().rposition(|a| !is_closure(a) && may_quit(a, &self.risky)).unwrap_or(0);
            self.waiting = Some((args[last].id, tmp.clone()));
            format!("({} = {})", tmp, r)
        } else {
            r
        };
        if name == "assume_init" && is_held(&out) {
            let inside = unmark(&out).unwrap();
            return format!("Rust::HeldAt.new({}.at({}))", atom(&r), self.type_ref(&inside));
        }
        if let ExprKind::Str(_) = &recv.kind {
            if sig.owner == "str" && (name == "to_string" || name == "to_owned") {
                return format!("+{}", r);
            }
        }
        let r = if self.cx.low && ["Vec", "Array", "VecDeque"].contains(&rname.as_str()) {
            let item = if con_name(&out) == "Iter" || con_name(&out) == "Option" { payload(&out).first().cloned() } else { None };
            let own = payload(&recv_ty).first().map(show);
            let item = item.filter(|x| matches!(x, Ty::Ref(t) | Ty::RefMut(t) if Some(show(t)) == own)); // and not a piece of the list, like `first_chunk`
            self.linked_items(r, item)
        } else {
            r
        };
        if self.repeatable(recv) {
            self.steady.insert(plain(&r));
        }
        let looks_up = LOOKUPS.contains(&name);
        let view = if looks_up && !args.is_empty() { self.key_view(&recv_ty, &args[0]) } else { None };
        let r = match view {
            Some(borrow) => {
                let map = if is_word(&r) { r.clone() } else { self.temp() };
                let r = if is_word(&r) { r } else { format!("({} = {})", map, r) };
                self.borrowed_key = Some((args[0].id, map, borrow));
                r
            }
            None => r,
        };
        // Does somebody ask where in a string another one starts?
        let shows = ["get", "get_unchecked", "chars", "char_indices"].contains(&name) || has_str(&out) && !["as_str", "to_str"].contains(&name);
        let whereabouts = sig.owner == "str" && shows && self.found.is_known("str");
        let own = if whereabouts && ["get", "get_unchecked"].contains(&name) {
            let k = self.slice_range(&args[0]);
            format!("Rust.part({}, :{}, {}) {{ |whole, range| whole.{}(range) }}", r, name, k, if name == "get" { "get_range" } else { "byte_slice" })
        } else if whereabouts && (name == "chars" || name == "char_indices") {
            format!("Rust.part({}, :{}, nil) {{ |whole| whole.{} }}", r, name, if name == "chars" { "chars_iter" } else { name })
        } else if sig.owner == "Iter" && name == "as_str" && self.found.is_known("str") {
            format!("Rust.rest_of({})", r)
        } else if whereabouts {
            let apart = match args.last() {
                Some(Expr { kind: ExprKind::Str(p), .. }) => p.len().to_string(),
                Some(p) if ["str", "String"].contains(&con_name(&self.ty(p)).as_str()) => {
                    let p = match &p.kind {
                        ExprKind::Ref(_, x) => x,
                        ExprKind::Method(x, m, _, _) if m == "as_str" && ["str", "String"].contains(&con_name(&self.ty(x)).as_str()) => x,
                        _ => p,
                    };
                    if self.repeatable(p) { format!("{}.bytesize", atom(&self.rv(p))) } else { ":unknown".to_string() }
                }
                _ => "nil".to_string(),
            };
            let mut whole = "whole".to_string();
            while self.name_of(&whole).is_some() {
                whole.push('_');
            }
            let call = self.finish_method(e, recv, name, args, &res, &sig, &whole, &out, wants_ref, &rname);
            format!("Rust.part({}, :{}, {}) {{ |{}| {} }}", r, name, apart, whole, call)
        } else {
            // What an array can do itself needs no iterator.
            let direct = r.ends_with(".iter") && !self.cx.low && sig.owner == "Iter" && self.iterates_list(recv);
            let list = if direct { r[..r.len() - 5].to_string() } else { String::new() };
            if direct && (name == "any" || name == "all") {
                self.finish_method(e, recv, name, args, &res, &sig, &list, &out, wants_ref, &rname)
            } else {
                let call = self.finish_method(e, recv, name, args, &res, &sig, &r, &out, wants_ref, &rname);
                if direct && (name == "map" || name == "filter") && call.starts_with(&r) {
                    self.listed = Some((call.clone(), format!("{}{}", list, &call[r.len()..])));
                }
                call
            }
        };
        // Adapters over owned items have to drop the ones nobody looks at.
        let own = match args.first().map(|a| self.own_ty(a)) {
            Some(state) if name == "scan" && sig.owner == "Iter" && (self.clones || self.needs_drop(&state)) => {
                let own = match if self.clones { self.dup_parts(&state) } else { None } {
                    Some(parts) => format!("{}.mine({})", own, parts),
                    None => own,
                };
                if self.needs_drop(&state) { format!("{}.holding({})", own, self.drop_parts(&state).unwrap_or("true".to_string())) } else { own }
            }
            _ => own,
        };
        let own = match &out {
            Ty::Con(n, item) if n == "Iter" && self.found.is_known_for_all("iterators") => match iter_name(&sig.owner, name, &item[0]) {
                Some(called) => format!("{}.called(\"{}\")", atom(&own), called),
                None => own,
            },
            _ => own,
        };
        let own = if name == "into_iter" {
            // Before the note of what std calls it, if somebody prints iterators.
            let at = own.rfind(".iter.called(").or(own.strip_suffix(".iter").map(|s| s.len()));
            let own = match at {
                Some(at) => format!("{}.{}{}", &own[..at], self.leaving(&self.own_ty(recv)), &own[at + 5..]),
                None => own,
            };
            self.keeping(own, &out, &self.own_ty(recv))
        } else {
            own
        };
        let whose = own.len();
        let mut own = self.owning(own, &out);
        if self.destructors && name == "into_iter" && own.len() > whose {
            own.push_str(&self.whose_room(&self.exact_ty(recv)));
        }
        if self.asks_size {
            if let Some(how) = hint_of(&sig.owner, name) {
                return format!("{}.guessing{}", atom(&own), how);
            }
        }
        own
    }

    // `list.iter()`, for a Vec, an array or a slice.
    pub(super) fn iterates_list(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Method(list, name, _, _) => name == "iter" && con_name(&strip(&self.cx.full(&self.cx.types[list.id]))) == "Vec",
            _ => false,
        }
    }

    // The `s` of `s.as_bytes()`, where only a byte or the length of that is asked for: a list of all of them, each
    // time around a loop, would take forever.
    pub(super) fn text_of_bytes(&self, recv: &Expr, s: &str) -> Option<String> {
        let ExprKind::Method(_, name, _, _) = &recv.kind else { return None };
        let std = self.cx.res.get(&recv.id).is_some_and(|r| !self.cx.sigs[r.callee.sig].user);
        if name != "as_bytes" || !std {
            return None;
        }
        s.strip_suffix(".bytes").map(|s| s.to_string()).or_else(|| Some(atom(s.strip_prefix("Rust.bytes_of(")?.strip_suffix(')')?)))
    }

    pub(super) fn finish_method(&mut self, e: &Expr, recv: &Expr, name: &str, args: &Vec<Expr>, res: &Res, sig: &Sig, r: &str, out: &Ty, wants_ref: bool, rname: &str) -> String {
        let recv_ty = self.cx.full(&res.recv);
        // A text in a text is what Ruby's own methods look for.
        let own = match name { "starts_with" => "start_with?", "ends_with" => "end_with?", "contains" => "include?", _ => "" };
        if !own.is_empty() && !self.cx.low && ["str", "String"].contains(&sig.owner.as_str()) && args.len() == 1 {
            let part = match &args[0].kind {
                ExprKind::Char(c) => Some(quoted(&c.to_string())),
                ExprKind::Str(_) | ExprKind::Path(_) if ["str", "String"].contains(&con_name(&self.ty(&args[0])).as_str()) => Some(self.rv(&args[0])),
                _ => None,
            };
            if let Some(part) = part {
                return format!("{}.{}({})", atom(r), own, part);
            }
        }
        if let (Some(text), false) = (self.text_of_bytes(recv, r), wants_ref) {
            match name {
                "len" => return format!("{}.bytesize", text),
                "is_empty" => return format!("{}.empty?", text),
                "first" => return format!("{}.byte_get(0)", text),
                "last" => return format!("{}.byte_get(-1)", text),
                "get" if !cuts(&self.ty(&args[0])) => return format!("{}.byte_get({})", text, strip_parens(&self.rv(&args[0]))),
                _ => {}
            }
        }
        let op = match name { "lt" => "<", "le" => "<=", "gt" => ">", "ge" => ">=", _ => "" };
        if is_dyn(&strip(&recv_ty)) && !(name.starts_with("as_") && is_dyn(&strip(out))) {
            let tr = match name { "eq" | "ne" => "PartialEq", "as_ref" => "AsRef", "as_mut" => "AsMut", "partial_cmp" => "PartialOrd", _ if !op.is_empty() => "PartialOrd", _ => "" };
            let of = args.first().map_or(strip(out), |x| strip(&self.own_ty(x)));
            if let Some(slot) = self.std_slot(&strip(&recv_ty), tr, &of) {
                let given: Vec<String> = args.iter().map(|x| self.rv(x)).collect();
                let s = if given.is_empty() { format!("{}.{}", atom(r), slot) } else { format!("{}.{}({})", atom(r), slot, given.join(", ")) };
                return if name == "ne" { format!("!{}", s) } else if op.is_empty() { s } else { format!("Rust.holds?({}, :{})", s, op) };
            }
        }
        if (name == "eq" || name == "ne") && !sig.user && args.len() == 1 && sig.owner != "Iter" {
            if let Some(eq) = self.items_eq(&recv_ty, &self.own_ty(&args[0])) {
                return format!("{}Rust.same_items?({}, {}, {})", if name == "ne" { "!" } else { "" }, strip_parens(r), self.rv(&args[0]), eq);
            }
        }
        if (!op.is_empty() || name == "ne") && sig.owner == "Any" {
            let with = strip(&self.own_ty(&args[0]));
            if con_name(&with) != con_name(&strip(&recv_ty)) {
                // The type can be compared with others, but left this operator to its trait.
                if let Some(c) = self.cx.callee(&strip(&recv_ty), if name == "ne" { "eq" } else { "partial_cmp" }, &vec![with]) {
                    let x = self.rv(&args[0]);
                    let call = format!("{}.{}({})", atom(r), self.name_ref(&c), x);
                    return if name == "ne" { format!("!{}", call) } else { format!("Rust.holds?({}, :{})", call, op) };
                }
            }
            if let (true, Some(s)) = (name == "ne" && self.cx.low, self.eq_in_place(recv, &args[0])) {
                return format!("!{}", s);
            }
            if ["eq", "ne"].contains(&name) && self.asks_eq(&recv_ty) {
                let x = self.rv(&args[0]);
                return format!("{}Rust.equal_items?({}, {})", if name == "ne" { "!" } else { "" }, r, x);
            }
            if name == "ne" && self.holds_ne(&recv_ty) {
                let x = self.rv(&args[0]);
                return format!("Rust.ne({}, {})", r, x);
            }
            if !op.is_empty() && self.holds_order(&recv_ty) {
                let x = self.rv(&args[0]);
                return format!("Rust.ordered?({}, :{}, {})", r, op, x);
            }
        }
        let moves_ref = name == "clone_from" && matches!(self.cx.exact(&res.recv), Ty::Ref(_)); // `r.clone_from(&&x)` lets r lead elsewhere
        let marked = if name.starts_with("clone_from") && !sig.user && !moves_ref { unborrowed(&self.cx.exact(&res.recv)).clone() } else { unit() };
        // (A method of a Box is filed under what is in there.)
        let boxed = if name == "clone_from" && clone_place(&marked).is_some() { unborrowed(&self.exact_ty(recv)).clone() } else { unit() };
        let marked = if is_mark(&boxed, "Box") { boxed } else { marked };
        let whole = is_mark(&marked, "Pin") || name == "clone_from" && self.cx.is_user(&con_name(&peel(&marked))) && self.cx.clones_as_box(&marked);
        if whole || self.refreshing(&marked).is_some() {
            let from = if whole { self.val(&args[0]) } else { self.rv(&args[0]) };
            let callee = Callee { self_ty: if name == "clone_from" { marked } else { res.callee.self_ty.clone() }, ..res.callee.clone() };
            return self.fill(sig, r, &callee, &vec![from], out);
        }
        if name == "max" || name == "min" {
            // Of owned items, these ask the items themselves.
            let item = payload(&recv_ty).first().cloned();
            if let (Some(t), "Iter") = (&item, sig.owner.as_str()) {
                if self.has_own_max(t) {
                    if let Some(c) = self.cx.callee(t, name, &Vec::new()) {
                        return format!("{}.reduce {{ |a, b| a.{}(b) }}", atom(r), self.name_ref(&c));
                    }
                }
            }
        }
        if self.may_refuse(sig, args, &recv_ty) {
            // Then it drops what it was given.
            let r = r.to_string();
            self.offered = args.iter().filter(|a| matches!(self.own_ty(a), Ty::Con(_, _)) && self.needs_drop(&self.own_ty(a))).map(|a| a.id).collect();
            if !self.offered.is_empty() {
                let outer = std::mem::take(&mut self.held);
                let call = self.take_call(e, recv, name, args, res, sig, &r, out, wants_ref, rname);
                let held = std::mem::replace(&mut self.held, outer);
                self.offered.clear();
                return if held.is_empty() { call } else { format!("Rust.moved({}, {} = nil)", call, held.join(" = ")) };
            }
        }
        self.take_call(e, recv, name, args, res, sig, r, out, wants_ref, rname)
    }

    // Can this library function panic before it has put away what it was given?
    pub(super) fn may_refuse(&mut self, sig: &Sig, args: &Vec<Expr>, recv_ty: &Ty) -> bool {
        if !self.any_drop || args.is_empty() || !self.offered.is_empty() {
            return false;
        }
        let first = matches!(&args[0].kind, ExprKind::Int(n, _) if n == "0");
        let compares = ["hash", "eq", "cmp", "partial_cmp"].iter().any(|f| self.risky.contains(*f));
        match (sig.owner.as_str(), sig.name.as_str()) {
            ("Vec" | "VecDeque", "insert") => !first,
            ("Vec", "splice") | ("RefCell", "replace") => true,
            ("HashSet" | "BTreeSet", "replace") => compares && !payload(recv_ty).is_empty(),
            _ => false,
        }
    }

    pub(super) fn take_call(&mut self, e: &Expr, recv: &Expr, name: &str, args: &Vec<Expr>, res: &Res, sig: &Sig, r: &str, out: &Ty, wants_ref: bool, rname: &str) -> String {
        let recv_ty = self.cx.full(&res.recv);
        self.check_known(sig, args, Some(&recv_ty), e.line);
        self.watch_tree(sig, &recv_ty, e.line);
        if has_mut(&out) {
            self.poke(&recv_ty);
            for a in args {
                let t = self.own_ty(a);
                self.poke(&t);
            }
        }
        let tidied = self.tidy(sig, args, &recv_ty);
        let mut tidier = tidied.as_ref().map(|t| format!("{}{}", atom(r), t)).unwrap_or(r.to_string());
        if sig.owner == "Iter" && ["max_by_key", "min_by_key", "is_sorted_by_key"].contains(&name) {
            if let Ty::Fn(_, key) = self.own_ty(&args[0]) {
                if self.needs_drop(&key) {
                    tidier = format!("{}.keyed({})", atom(r), self.drop_parts(&key).unwrap_or("true".to_string()));
                }
            }
        }
        let r = tidier.as_str();
        let done = tidied.is_some() && name != "or_default";
        if name == "addr" {
            self.asks_where(recv);
            self.found.want("where".to_string());
        }
        if name == "as_slices" && !self.asks_capacity {
            self.found.want("rings".to_string()); // std reads a VecDeque<u8> by halves
        }
        match if done { "" } else { name } {
            "collect" if con_name(out) == "String" && self.asks_capacity => {
                return format!("{}.{}", atom(r), self.text_of(&payload(&recv_ty)[0]));
            }
            "collect" => {
                if let Some(c) = self.from_iter(out, &recv_ty) {
                    let class = self.class_ref(out);
                    return format!("{}.{}({})", class, self.name_ref(&c), r);
                }
                let how = self.collector(out, &payload(&recv_ty)[0], e.line);
                if self.asks_capacity && how.starts_with("to_vec(") && is_own(&self.exact_ty(e)) {
                    return format!("Rust.shrunk({}.{})", atom(r), how); // a `Box<[T]>` has no room to spare
                }
                if let Some((long, short)) = &self.listed {
                    if how == "to_a" && long == r {
                        return short.clone();
                    }
                }
                return format!("{}{}.{}", atom(r), self.anew(e, recv), how);
            }
            "flatten" | "flat_map" if sig.owner == "Iter" => {
                let inner = match args.first().map(|a| self.own_ty(a)) {
                    Some(Ty::Fn(_, r)) => *r,
                    _ => payload(&recv_ty)[0].clone(),
                };
                let inside = strip(&inner);
                let known = self.asks_size || self.found.is_known("held closures");
                if self.needs_drop(&inner) {
                    self.tidies = true; // for `flat?`
                }
                let each = self.to_iter("x", &inner);
                let each = match args.first() {
                    _ if !self.own_ways => each,
                    None => match self.cx.item_of(&self.exact_ty(recv)) { Some(x) => self.housed(each, &self.cx.exact(&x)), None => each },
                    Some(f) => match self.cx.exact(&self.cx.types[f.id]) { Ty::Fn(_, r) => self.housed(each, &r), _ => each },
                };
                let special = match &inner {
                    // (A `&mut Option<String>` is a cell, which the runtime would take for an iterator of the program's.)
                    Ty::RefMut(_) => (each != "x.iter_mut" || self.kind(&inside) == Kind::Value) && !is_con(&inside, "Iter"),
                    _ => self.cx.is_user(&con_name(&inside)) && each != "Rust.iter(x)" || self.drops_error(&inner),
                };
                if special {
                    // Runtime's flatten can only guess how to go through things.
                    let r = if name == "flatten" { r.to_string() } else { self.with_block(&res.callee, r, args, out).replacen(".flat_map", ".map", 1) };
                    let told = if known && is_con(&inside, "Result") { "(:maybe)" } else { "" };
                    return format!("{}.map {{ |x| {} }}.flatten{}", atom(&r), each, told);
                }
                let mut call = self.with_block(&res.callee, r, args, out);
                // What a closure makes counts, not that it is taken for an iterator.
                let inner = match args.first().map(|a| &a.kind) {
                    Some(ExprKind::Closure(_, body, _)) => self.own_ty(body),
                    _ => inner,
                };
                let held = strip(&inner);
                let mut told = None;
                if con_name(&held) == "Array" && call[atom(r).len()..].starts_with('.') {
                    let lent = matches!(peel(&inner), Ty::Ref(_) | Ty::RefMut(_)) && known;
                    told = Some(format!("{}{}", &con_name(&payload(&held)[1])[1..], if lent { ", true" } else { "" }));
                } else if known {
                    match self.makes_one(&inner).or_else(|| match args.first() { Some(f) => self.one_shot(f), None => self.of_one_shots(recv) }) {
                        Some(true) => told = Some(":maybe".to_string()),
                        None => self.found.want("iterators of one".to_string()), // (it is `known` why that matters)
                        _ => {}
                    }
                }
                // Whoever clones it while it goes through one of them clones what is left of that.
                let opened = if self.clones && [".mine", ".cells("].iter().any(|w| each.contains(w)) { format!(".opening {{ |x| {} }}", each) } else { String::new() };
                if let Some(each) = told {
                    // `flat_map(3) { .. }`, but `flat_map(3, &method(:f))`
                    let at = atom(r).len() + 1 + name.len();
                    if call[at..].starts_with('(') {
                        call.insert_str(at + 1, &format!("{}, ", each));
                    } else {
                        call.insert_str(at, &format!("({})", each));
                    }
                }
                return call + &opened;
            }
            "next" if sig.owner == "Iter" && r.ends_with(".chars_iter") && !self.cx.low => return format!("{}.first_char", &r[..r.len() - 11]),
            "count" if sig.owner == "Iter" && r.ends_with(".chars_iter") && !self.cx.low => return format!("{}.length", &r[..r.len() - 11]),
            "then_some" if args.iter().all(|a| self.repeatable(a)) => {
                let x = self.val(&args[0]);
                return format!("({} ? Some[{}] : None)", atom(r), x);
            }
            "to_string" if self.asks_capacity && !is_int(&rname) && !["str", "String", "Cow", "char", "bool"].contains(&rname) => return format!("Rust.formatted(0, Rust::Arguments[[{}]])", r),
            "to_string" if self.asks_capacity && is_int(&rname) && is_signed(&rname) => {
                let digits = (int_bits(&rname) as f64 * 0.30103) as usize + 1;
                return format!("Rust.digits({}, {})", r, if rname == "i64" || rname == "isize" { 19 } else { digits });
            }
            "extend" if !self.asks_capacity && (self.own_ways || (self.catches || self.any_drop) && self.works(&args[0])) && tidied.is_none() && ["Vec", "VecDeque", "LinkedList", "String", "HashMap", "HashSet"].contains(&sig.owner.as_str()) => {
                // What came before a panic is there to stay.
                let items = self.val(&args[0]);
                let items = self.own_items(items, &args[0], &recv_ty);
                let items = if sig.owner == "LinkedList" { format!("Rust.iter({}).linked", strip_parens(&items)) } else { items };
                return format!("Rust.extend({}, {})", r, items);
            }
            "extend" if self.asks_capacity && ["Vec", "VecDeque", "String", "HashMap", "HashSet"].contains(&sig.owner.as_str()) => {
                let item = self.cx.item_of(&self.ty(&args[0])).map(|t| con_name(&self.cx.full(&t))).unwrap_or_default();
                let items = self.val(&args[0]);
                let items = self.own_items(items, &args[0], &recv_ty);
                let kind = match sig.owner.as_str() {
                    "String" if item == "char" => ", :chars".to_string(),
                    "String" if is_con(&self.own_ty(&args[0]), "Array") && matches!(self.cx.item_of(&self.own_ty(&args[0])), Some(Ty::Ref(_))) => ", :whole".to_string(),
                    "Vec" | "VecDeque" => {
                        let size = self.bytes_of(&payload(&recv_ty)[0]).0;
                        format!(", {}, {}", if sig.owner == "Vec" { ":vec" } else { ":deque" }, size)
                    }
                    _ => String::new(),
                };
                return format!("Rust.extend({}, {}{})", r, items, kind);
            }
            "into_iter" if self.asks_capacity && ["Vec", "VecDeque", "BinaryHeap"].contains(&sig.owner.as_str()) && con_name(&recv_ty) == sig.owner && sig.self_kind == SelfKind::Value => {
                return self.owned_iter(r, &recv_ty);
            }
            "clone_into" if self.asks_capacity && self.kind(&strip(&self.own_ty(&args[0]))) == Kind::InPlace && !self.needs_drop(&recv_ty) => {
                let to = self.rv(&args[0]);
                return format!("Rust.clone_from({}, {})", to, r);
            }
            "clone_from" if self.asks_capacity && !matches!(self.cx.full(&res.recv), Ty::Ref(_)) && tidied.is_none() && (self.kind(&recv_ty) == Kind::InPlace || is_con(&recv_ty, "Cow")) && !self.needs_drop(&recv_ty) => {
                let from = self.rv(&args[0]);
                return format!("Rust.clone_from({}, {})", r, from);
            }
            // The same operators as methods, and what goes by `==` in a list. See Rust.nan_in?.
            "eq" | "ne" | "lt" | "le" | "gt" | "ge" if sig.owner != "Iter" && self.nested_float(&recv_ty) && !self.holds_order(&recv_ty) && (name == "eq" || !self.holds_ne(&recv_ty)) => {
                let y = self.rv(&args[0]);
                let op = match name { "eq" => "==", "ne" => "!=", "lt" => "<", "le" => "<=", "gt" => ">", _ => ">=" };
                return format!("Rust.{}({}, {})", float_test(op), r, y);
            }
            "contains" | "starts_with" | "ends_with" | "dedup" if ["Vec", "Array", "VecDeque", "LinkedList", "Slice"].contains(&sig.owner.as_str()) && self.nested_float(&recv_ty) => {
                if name == "dedup" {
                    return format!("{}.dedup_by {{ |a, b| Rust.eq(a, b) }}", atom(r));
                }
                let y = self.rv(&args[0]);
                return format!("Rust.{}({}, {})", if name == "contains" { "holds" } else { name }, r, y);
            }
            "splice" if sig.owner == "Vec" && (self.splices || self.asks_capacity) => {
                let call = self.with_block(&res.callee, r, args, out);
                let call = if self.splices { call.replacen(".splice_at(", ".splice_later(", 1) } else { call };
                return format!("{}, {})", &call[..call.len() - 1], self.item_size("Vec", &recv_ty));
            }
            // What is in the way goes when the panic passes: `lock().unwrap()` lets go of a poisoned lock.
            "unwrap" | "expect" | "unwrap_err" | "expect_err" if sig.owner == "Result" && self.needs_drop(&payload(&recv_ty)[if name.ends_with("_err") { 0 } else { 1 }]) => {
                let other = payload(&recv_ty)[if name.ends_with("_err") { 0 } else { 1 }].clone();
                let parts = self.drop_parts(&other).map(|p| format!(", {}", p)).unwrap_or_default();
                let msg = args.first().map(|a| format!(", {}", self.val(a))).unwrap_or_default();
                return format!("{}.or_let_go(:{}{}{})", atom(r), name, if msg.is_empty() { ", nil" } else { &msg }, parts);
            }
            // Of an `Option<&mut i32>`, that is a reference to the number.
            "as_deref_mut" if wants_ref && matches!(self.cx.own(&payload(&recv_ty)[0]), Ty::RefMut(_)) || name == "as_deref_mut" && wants_ref && is_guard(&con_name(&payload(&recv_ty)[0])) => {
                return format!("{}.as_held_mut", atom(r));
            }
            "extend_from_slice" | "extend_from_within" if sig.owner == "Vec" && self.copies_one_by_one(&payload(&recv_ty)[0]) => {
                self.tidies = true;
                let copy = self.dup_block(&payload(&recv_ty)[0]);
                let from = if name == "extend_from_within" { self.slice_range(&args[0]) } else { self.rv(&args[0]) };
                return format!("{}.tidy.{}({}){}", atom(r), name, strip_parens(&from), copy);
            }
            "drain" if self.leaks && ["Vec", "VecDeque"].contains(&sig.owner.as_str()) => {
                return self.with_block(&res.callee, r, args, out).replacen(".drain(", ".drain_open(", 1);
            }
            // What is Copy is copied, whatever its `clone` would do.
            "get" | "clone" if is_con(&recv_ty, "Cell") && (name == "clone" || sig.owner == "Cell") && self.clones_itself(&payload(&recv_ty)[0]) => {
                let v = format!("{}.v.bit_dup", atom(r));
                return if name == "get" { v } else { format!("Rust::Cell.new({})", v) };
            }
            "set" if sig.owner == "Cell" && self.needs_drop(&recv_ty) => {
                let held = payload(&recv_ty)[0].clone();
                let x = self.val(&args[0]);
                return format!("Rust.reset({}, {}{})", r, x, self.drop_parts(&held).map(|p| format!(", {}", p)).unwrap_or_default());
            }
            // `pin.set(*pin + 1)` goes through the program's DerefMut only once it has what is to be set.
            "set" if r.contains('\u{1}') && self.is_place(recv) && sig.rb.starts_with("Rust.set_pinned(") => {
                let x = self.val(&args[0]);
                return format!("Rust.set_pinned(nil, {}) {{ {} }}", x, r);
            }
            "by_ref" if self.own_iters && self.cx.is_user(&con_name(&strip(&self.own_ty(recv)))) => {
                // What only borrows the iterator is still its own.
                let t = strip(&self.own_ty(recv));
                if !self.std_args.contains(&e.id) && self.unseen_ways.get(&con_name(&t)).is_some_and(|list| list.iter().any(|(own, _)| ON_LOAN.contains(&own.as_str()))) {
                    self.refuse_unseen(&t, "by_ref", e.line);
                }
                return if self.own_ways { format!("{}.on_loan", atom(r)) } else if self.lends_iters() { format!("{}.lend", atom(r)) } else { r.to_string() };
            }
            "by_ref" if self.lends_iters() => return format!("{}.lend", atom(r)),
            "peekable" if !self.cx.is_copy(&payload(&recv_ty)[0]) => {
                let parts = self.dup_parts(&payload(&recv_ty)[0]).unwrap_or("true".to_string());
                return format!("{}.peekable({}){}", atom(r), parts, self.cells(&payload(&recv_ty)[0], "core/src/option.rs:2280:31"));
            }
            "partition" if con_name(&payload(out)[0]) != "Vec" => {
                let into = self.how(&payload(out)[0], &payload(&recv_ty)[0], e.line);
                let call = self.with_block(&res.callee, r, args, out);
                // Each half needs a table of its own.
                let both = if into.contains(".new(") { format!("{}, {}", into, into) } else { into };
                return call.replacen(".partition", &format!(".partition({})", both), 1);
            }
            "cloned" | "copied" | "sum" | "product" if self.cx.low && matches!(payload(&recv_ty).first(), Some(Ty::Ref(t)) if self.is_placed(t)) => {
                let plain = format!("{}.map {{ |x| Rust.deref(x) }}", atom(r));
                if name == "cloned" || name == "copied" {
                    return plain;
                }
                return format!("{}.{}(:{})", plain, name, con_name(out));
            }
            "cloned" | "copied" if matches!(payload(&recv_ty).first(), Some(Ty::RefMut(t)) if self.kind(t) == Kind::Value) => {
                return format!("{}.map {{ |x| x.v }}", atom(r));
            }
            "get" | "get_mut" | "get_unchecked" | "get_unchecked_mut" if !args.is_empty() && cuts(&self.ty(&args[0])) && sig.owner != "str" && sig.owner.starts_with("Vec") => {
                let k = self.slice_range(&args[0]);
                let got = format!("{}.get_slice({}, {})", atom(r), strip_parens(&k), name.ends_with("_mut"));
                return if name.contains("unchecked") { format!("{}.unwrap", got) } else { got };
            }
            "clone_from" if matches!(self.cx.full(&res.recv), Ty::Ref(_)) => {
                let from = self.val(&args[0]);
                return format!("{}.v = {}", atom(r), from);
            }
            "clone_from" if self.kind(&recv_ty) == Kind::InPlace && self.needs_drop(&recv_ty) => {
                let from = self.val(&args[0]);
                return format!("Rust.overwrite({}, {})", r, self.dup_with(&from, &recv_ty, "deep_dup"));
            }
            "clone_from" if self.kind(&recv_ty) == Kind::InPlace => {
                let from = self.val(&args[0]);
                return format!("{}.replace({})", atom(r), self.dup_with(&from, &recv_ty, "deep_dup"));
            }
            "try_into" => {
                let from = self.cx.types[recv.id].clone();
                return self.try_convert(r, &from, out, e.line);
            }
            "sum" | "product" => return self.summed(r, name, &recv_ty, out),
            "into" => {
                let mut from = self.cx.full_own(&self.cx.types[recv.id]);
                // `s[1..].into()`: there are no values of type str or [T], so it is a reference that is converted.
                let part = matches!(&recv.kind, ExprKind::Index(_, i) if cuts(&self.ty(i)));
                if matches!(&from, Ty::Con(n, _) if n == "str") || part && !matches!(from, Ty::Ref(_) | Ty::RefMut(_)) {
                    from = ref_to(from);
                }
                let to = self.cx.full_own(&self.cx.types[e.id]);
                if let (Ty::Con(n, x), Ty::Ref(_) | Ty::RefMut(_)) = (&to, &from) {
                    if n == "NonNull" {
                        return self.pointer_to(recv, &x[0]);
                    }
                }
                return self.convert(r, &from, &to, e.line);
            }
            "parse" => {
                let target = payload(out)[0].clone();
                let n = con_name(&target);
                if self.cx.in_rust(&n) {
                    if let Some(c) = self.cx.callee(&target, "from_str", &Vec::new()) {
                        let class = self.class_ref(&target);
                        return format!("{}.{}({})", class, self.name_ref(&c), r);
                    }
                }
                return format!("{}.parse(:{})", atom(r), n);
            }
            "concat" | "join" | "connect" if sig.owner == "Vec" && self.lender(&recv_ty).is_some() => {
                let borrow = self.lender(&recv_ty).unwrap();
                let text = con_name(out) == "String";
                let sep = if name == "concat" { if text { "\"\"".to_string() } else { "[]".to_string() } } else if text { self.rv(&args[0]) } else { self.separator(&args[0]) };
                let all = format!("Rust.join_lent({}, {}, :{})", r, sep, borrow);
                return if text || self.is_flat(&payload(out)[0]) { all } else { self.dup_with(&all, out, "deep_dup") };
            }
            "concat" if sig.owner == "Vec" => {
                if con_name(out) == "String" {
                    return format!("{}.join", atom(r));
                }
                let all = format!("{}.flatten(1)", atom(&unwrapped(r, &recv_ty)));
                let item = &payload(out)[0];
                return if self.is_flat(item) { all } else { let copy = self.dup_with(&all, out, "deep_dup"); self.clone_site(copy, item, "core/src/ops/function.rs:166:5") };
            }
            "join" | "connect" if con_name(out) == "Vec" => {
                let sep = self.separator(&args[0]);
                let item = payload(out)[0].clone();
                if clone_place(&self.cx.exact(&item)).is_some() {
                    // The separator by itself is cloned at a place of its own.
                    let lone = !["Vec", "Array"].contains(&con_name(&strip(&self.own_ty(&args[0]))).as_str());
                    let between = self.dup_block_at(&item, if lone { "alloc/src/slice.rs:770:29" } else { "core/src/ops/function.rs:166:5" });
                    return format!("{}.join_cells({}, ->{}){}", atom(&unwrapped(r, &recv_ty)), sep, between.replacen(" { |x| ", "(x) { ", 1), self.dup_block_at(&item, "core/src/ops/function.rs:166:5"));
                }
                let all = format!("{}.join_slices({})", atom(&unwrapped(r, &recv_ty)), sep);
                return if self.is_flat(&item) { all } else { self.dup_with(&all, out, "deep_dup") };
            }
            "or_default" => {
                let v = payload(&recv_ty)[1].clone();
                let d = self.default_of(&v);
                let cell = if wants_ref { "_ref" } else { "" };
                if self.is_noticed(&d, &v) {
                    return format!("{}.or_insert_with{} {{ {} }}", atom(r), cell, d);
                }
                return format!("{}.or_insert{}({})", atom(r), cell, d);
            }
            "unwrap_or_default" | "map_or_default" => {
                let d = self.default_of(out);
                if self.is_noticed(&d, out) {
                    if name == "unwrap_or_default" {
                        return format!("{}.or_default {{ {} }}", atom(r), d);
                    }
                    let f = self.val(&args[0]);
                    let x = free_name("x", &f);
                    return format!("({}).then {{ |{}| {}.{}? ? {}.map(&{}).unwrap : {} }}", r, x, x, if sig.owner == "Option" { "some" } else { "ok" }, x, atom(&f), d);
                }
                return self.with_block(&res.callee, r, args, out);
            }
            "unzip" if sig.owner == "Iter" => {
                let two = payload(out);
                let items = payload(&payload(&recv_ty)[0]);
                let (a, b) = (self.how(&two[0], &items[0], e.line), self.how(&two[1], &items[1], e.line));
                return format!("{}.unzip({}, {})", atom(r), a, b);
            }
            "as_ref" if sig.owner == "Any" && is_con(&strip(&recv_ty), "Iter") => return format!("{}.{}", atom(r), if self.cx.low { "rest_slice" } else { "rest_array" }),
            "borrow" | "borrow_mut" if sig.owner == "Any" => {
                // `Arc<T>: Borrow<T>`, but also `T: Borrow<T>` for whatever T is.
                let (to, mut from, mut r) = (strip(out), strip(&recv_ty), r.to_string());
                while (is_con(&from, "Cow") || is_con(&from, "Rc")) && con_name(&from) != con_name(&to) {
                    let Some(next) = self.cx.deref_step(&from) else { break };
                    r = self.step(r, &from);
                    from = strip(&self.cx.full(&next));
                }
                return r;
            }
            "as_ref" if sig.owner == "Any" => {
                let to = con_name(out);
                // `Cow<str>` and `Rc<str>` lend what is in them.
                let (mut r, mut from) = (r.to_string(), strip(&recv_ty));
                while (is_con(&from, "Cow") || is_con(&from, "Rc")) && con_name(&from) != to {
                    let Some(next) = self.cx.deref_step(&from) else { break };
                    r = self.step(r, &from);
                    from = strip(&self.cx.full(&next));
                }
                if let ("Cell" | "MaybeUninit", Some(Ty::Con(n, of)), true) = (con_name(&from).as_str(), payload(&from).first(), is_slice(&strip(out)) || is_con(&strip(out), "Array")) {
                    if n == "Array" && is_con(&from, "Cell") {
                        return format!("{}.cells", atom(&r));
                    } else if n == "Array" {
                        let list = Ty::Con(n.clone(), [vec![con1("MaybeUninit", of[0].clone())], of[1..].to_vec()].concat());
                        return format!("{}.at({}).v", atom(&r), self.type_ref(&list));
                    }
                }
                return match (core_class(&con_name(&from)).as_str(), core_class(&to).as_str()) {
                    ("String", "Array") => format!("{}.bytes", atom(&r)),
                    ("String", "Rust::Path") => format!("Rust::Path[{}]", r),
                    ("Rust::Path", "String") => format!("{}.s", atom(&r)),
                    _ => r,
                };
            }
            "union" | "intersection" | "difference" | "symmetric_difference" if sig.owner == "HashSet" && (self.asks_size || payload(&recv_ty).len() > 1) => {
                let other = self.rv(&args[0]);
                return format!("{}.{}{}({})", atom(r), name, if self.asks_size { "_iter" } else { "" }, other);
            }
            "hasher" => {
                if self.table(&recv_ty, None, None).is_none() {
                    return self.default_of(&strip(out));
                }
                return format!("{}.hasher", atom(r));
            }
            "hash" => {
                let h = self.val(&args[0]);
                let ht = hasher(&self.own_ty(&args[0]));
                return self.hash_once(r, &recv_ty, &h, &ht);
            }
            _ if sig.owner == "Vec" && (name.starts_with("sort") || name.starts_with("select_nth")) => {
                let mut sorts = false;
                let led = self.staying(&sig.clone(), &res.callee, vec![r.to_string()], &mut |g, list| {
                    let s = g.sort(&list[0], &recv_ty, name, args, &res.callee, out);
                    sorts = s.is_some();
                    s.unwrap_or(String::new())
                });
                if let Some(s) = led.filter(|_| sorts).or_else(|| self.sort(r, &recv_ty, name, args, &res.callee, out)) {
                    return s;
                }
            }
            "type_id" => {
                // A bare `dyn Any` is a boxed one: the box has a type of its own.
                let opened = match &recv.kind {
                    ExprKind::Unary(op, b) => op == "*" && !matches!(self.own_ty(b), Ty::Ref(_) | Ty::RefMut(_)),
                    _ => false,
                };
                let whole = self.cx.exact(&self.cx.types[recv.id]);
                let own = strip_ref(&whole);
                let inside = (opened || is_borrow(&whole)) && is_dyn(&own) && unboxed(&own).is_none();
                return if inside { format!("{}.type_id", atom(r)) } else { self.id_after(r, &own) };
            }
            "downcast_ref" | "is" | "downcast_mut" | "downcast" => {
                let mut kept = false;
                let t = if name == "is" { self.turbofish(e) } else { payload(out)[0].clone() };
                let t = match &t {
                    Ty::Ref(x) | Ty::RefMut(x) if name != "is" && name != "downcast" => *x.clone(),
                    Ty::Con(n, of) if name == "downcast" && (n == "Box" || n == HELD) => {
                        kept = n == HELD;
                        of[0].clone()
                    }
                    Ty::Con(n, of) if name == "downcast" && (n == "Rc" || n == "Arc") && is_con(&strip(&recv_ty), "Rc") => of[0].clone(),
                    _ => t,
                };
                let how = if name == "is" { "is_type" } else if name == "downcast_mut" && wants_ref || name == "downcast_ref" && self.wants_cell(out) { "downcast_mut_ref" } else if kept { "downcast_held" } else { name };
                return format!("{}.{}(\"{}\")", atom(r), how, self.known_by(&t));
            }
            _ => {}
        }
        if sig.rb.is_empty() && wants_ref {
            let mut c = sig.clone();
            c.rb = format!("$0.{}_ref{}", name, "");
            let mut vals = Vec::new();
            for (i, a) in args.iter().enumerate() {
                if takes_block(&sig, i) && i == args.len() - 1 {
                    let hollow = wants_result(&sig, i) && self.is_procedure(a);
                    self.outlived = outlives(&sig, &out);
                    let (inside, text) = self.block_arg(a, hollow);
                    let list = if vals.is_empty() { String::new() } else { format!("({})", vals.join(", ")) };
                    if inside && !is_con(&out, "Iter") && self.owns_code(a, &text[1..]) {
                        self.owning_iters = self.owning_iters || sig.owner == "Iter";
                        let mut recv = r.to_string();
                        let (before, used_up) = self.used_by_call(&text, &mut recv, &mut vals, "");
                        vals.push("&f".to_string());
                        return first_then(&before, using(&used_up, &format!("{}.{}_ref({})", atom(&recv), name, vals.join(", "))));
                    }
                    if inside {
                        vals.push(text);
                        return format!("{}.{}_ref({})", atom(r), name, vals.join(", "));
                    }
                    return format!("{}.{}_ref{}{}", atom(r), name, list, text);
                }
                vals.push(self.kept_val(a));
            }
            let list = if vals.is_empty() { String::new() } else { format!("({})", vals.join(", ")) };
            return format!("{}.{}_ref{}", atom(r), name, list);
        }
        if done && (name == "clone_from" || name == "clone_from_slice") {
            let from = self.rv(&args[0]);
            let kind = con_name(&recv_ty);
            // A list clones its items one by one, a map all of it.
            let how = if ["Vec", "Array", "VecDeque", "BinaryHeap"].contains(&kind.as_str()) { self.dup_block(&payload(&recv_ty)[0]) } else { self.dup_block(&recv_ty) };
            return format!("{}.{}{}({}){}", r, name, if kind == "VecDeque" { "_deque" } else { "" }, from, how);
        }
        // (It is a method of a Vec, which clones the item in another place.)
        let callee = if name == "resize" && is_con(&recv_ty, "VecDeque") { Callee { self_ty: recv_ty.clone(), ..res.callee.clone() } } else { res.callee.clone() };
        let call = self.with_block(&callee, r, args, out);
        if done && con_name(&recv_ty) == "VecDeque" && name.starts_with("retain") {
            return call.replacen(&format!(".tidy.{}", name), &format!(".tidy.{}_deque", name), 1);
        }
        if self.any_drop && sig.owner == "bool" && ["then_some", "ok_or"].contains(&name) {
            let t = self.own_ty(&args[0]);
            if self.needs_drop(&t) {
                self.tidies = true;
                let parts = self.drop_parts(&t).unwrap_or("true".to_string());
                return format!("{}, {})", &call[..call.len() - 1], parts);
            }
        }
        call
    }

    pub(super) fn turbofish(&mut self, e: &Expr) -> Ty {
        match &e.kind {
            ExprKind::Method(_, _, gens, _) if !gens.is_empty() => {
                let t = self.cx.lower(&gens[0]);
                if self.cx.holds_boxes { self.cx.exact(&t) } else { t }
            }
            _ => unit(),
        }
    }

    pub(super) fn from_iter(&mut self, t: &Ty, from: &Ty) -> Option<Callee> {
        // (Std's types can be made from the program's own, too, if it says how.)
        let given = payload(&strip(from));
        if !self.cx.in_rust(&con_name(t)) && !given.first().is_some_and(|i| self.is_own_item(i)) {
            return None;
        }
        self.cx.from_iter(t, from)
    }

    // Does this make an iterator that std sees to have one item at most? (Of its type we may only know that it is an iterator. None if
    // the way it is written does not tell either.)
    fn one_shot(&self, e: &Expr) -> Option<bool> {
        let known = match &e.kind {
            ExprKind::Closure(_, body, _) => return self.one_shot(body),
            ExprKind::Path(p) if ["once", "once_with", "empty"].contains(&p.canon[p.canon.len() - 1].as_str()) && self.cx.calls.get(&e.id).is_some_and(|c| self.cx.sigs[c.sig].owner == "iter") => return Some(true),
            _ => match self.own_ty(e) {
                Ty::Fn(_, r) => self.makes_one(&r),
                t => self.makes_one(&t),
            },
        };
        known.or_else(|| match &e.kind {
            ExprKind::Block(Block { tail: Some(x), .. }) | ExprKind::Ref(true, x) | ExprKind::Call(x, _) => self.one_shot(x),
            ExprKind::If(_, Block { tail: Some(x), .. }, _) => self.one_shot(x),
            ExprKind::Match(_, arms) => arms.iter().find_map(|a| self.one_shot(&a.body)),
            ExprKind::Path(p) if p.segs.len() == 1 => self.variable(p).and_then(|n| self.iters.get(&n)).and_then(|init| self.one_shot(init)),
            ExprKind::Method(x, m, _, _) => {
                let sig = self.cx.res.get(&e.id).map(|r| &self.cx.sigs[r.callee.sig]).filter(|s| !s.user)?;
                match m.as_str() {
                    "map" | "filter" | "filter_map" | "cloned" | "copied" | "by_ref" | "into_iter" | "clone" if sig.owner == "Iter" => self.one_shot(x),
                    "into_iter" => self.makes_one(&self.own_ty(x)),
                    "iter" | "iter_mut" => self.makes_one(&self.own_ty(x)).map(|one| one && !is_con(&strip(&self.own_ty(x)), "Array")),
                    _ => Some(false),
                }
            }
            _ => None,
        })
    }

    fn makes_one(&self, t: &Ty) -> Option<bool> {
        one_at_most(t, &|by| {
            let Ty::Con(name, args) = self.cx.concrete(by) else { return false };
            let c = Callee { sig: name[5..].parse().unwrap(), args: args[..args.len() - 1].to_vec(), self_ty: args[args.len() - 1].clone() };
            self.found.is_known(&whose_one(&self.cx.close(&c)))
        })
    }

    // Tells those who call this function whether its `impl Iterator` is such a one.
    pub(super) fn note_shot(&mut self, c: &Callee, body: &Block) {
        if !self.cx.shots || !matches!(self.cx.own(&self.cx.sigs[c.sig].ret), Ty::Con(n, args) if n == "Iter" && args.len() == 1) {
            return;
        }
        let mut one = body.tail.as_ref().and_then(|x| self.one_shot(x));
        walk_block(body, &mut |x| {
            if let (ExprKind::Return(Some(x)), None) = (&x.kind, one) {
                one = self.one_shot(x);
            }
        });
        if one == Some(true) {
            self.found.want(whose_one(c));
        }
    }

    // The same for the items of an iterator.
    fn of_one_shots(&self, e: &Expr) -> Option<bool> {
        self.cx.item_of(&self.exact_ty(e)).and_then(|t| self.makes_one(&t)).or_else(|| match &e.kind {
            ExprKind::Method(x, m, _, args) => match m.as_str() {
                "map" => args.first().and_then(|f| self.one_shot(f)),
                "iter" | "iter_mut" | "into_iter" | "drain" | "by_ref" | "rev" | "filter" | "inspect" | "fuse" | "peekable" | "skip" | "take" | "step_by" | "skip_while" | "take_while" | "chain" => self.of_one_shots(x),
                _ => None,
            },
            ExprKind::Array(xs, _) => xs.iter().find_map(|x| self.one_shot(x)),
            _ => None,
        })
    }

    // What to say of `into_iter()` of this: that a collect() can not take over its memory, or how large its items are, if somebody asks.
    pub(super) fn whose_room(&mut self, t: &Ty) -> String {
        if !self.needs_drop(&self.cx.full(&strip(t))) {
            // Only closures can tell then.
            return if con_name(t) == "Vec" && self.found.is_known("held closures") { ".vec".to_string() } else { String::new() };
        }
        match con_name(t).as_str() {
            "Iter" => String::new(),
            "Vec" | "BinaryHeap" if self.found.is_known("room") => {
                let (size, align) = self.bytes_of(&payload(t)[0]);
                format!(".sized({}, {})", size, align)
            }
            "Vec" | "BinaryHeap" => String::new(),
            _ => ".fixed".to_string(),
        }
    }

    // The Vec that the items of an iterator come from, or None if they do not. None at all if that is not to be seen here.
    fn vec_behind(&self, e: &Expr) -> Option<Option<Ty>> {
        let t = self.exact_ty(e);
        match con_name(&t).as_str() {
            "Vec" | "BinaryHeap" => return Some(if matches!(t, Ty::Con(_, _)) { payload(&t).into_iter().next() } else { None }),
            "Iter" => {}
            _ => return Some(None),
        }
        let ExprKind::Method(x, name, _, _) = &e.kind else { return None };
        let sig = &self.cx.sigs[self.cx.res.get(&e.id)?.callee.sig];
        if sig.user {
            return None;
        }
        if sig.owner == "Iter" || name == "into_iter" { self.vec_behind(x) } else { Some(None) }
    }

    // Before a collect() of what is in `from`: does std make a new list, and not where the old one is? That shows if there is a panic.
    pub(super) fn anew(&mut self, e: &Expr, from: &Expr) -> String {
        let mut t = self.exact_ty(e);
        while ["Option", "Result"].contains(&con_name(&t).as_str()) {
            t = payload(&t)[0].clone();
        }
        if self.own_iters && is_con(&t, "String") {
            return ".linked".to_string();
        }
        if is_con(&t, "LinkedList") && (self.own_iters || self.any_drop && self.needs_drop(&self.cx.full(&t))) {
            return ".linked".to_string();
        }
        if !self.destructors || self.asks_capacity || !self.needs_drop(&self.cx.full(&t)) && !self.found.is_known("held closures") {
            return String::new();
        }
        let items = payload(&t);
        let item = match con_name(&t).as_str() {
            "Vec" | "VecDeque" | "BinaryHeap" | "BTreeSet" => items[0].clone(),
            "BTreeMap" => tuple(items[..2].to_vec()),
            "Rc" if is_slice(&items[0]) => payload(&items[0])[0].clone(),
            _ => return String::new(),
        };
        let (size, align) = self.bytes_of(&item);
        match self.vec_behind(from) {
            Some(Some(was)) => {
                let (had, at) = self.bytes_of(&was);
                if size > 0 && had >= size && at == align { String::new() } else { ".anew".to_string() }
            }
            Some(None) => String::new(),
            None => {
                self.found.want("room".to_string());
                format!(".fit({}, {})", size, align)
            }
        }
    }

    // How a HashMap or HashSet comes to be. With std's RandomState it is a plain Hash or Set; with
    // anybody else's hasher it has to be laid out as std would, because then the order shows.
    pub(super) fn table(&mut self, t: &Ty, builder: Option<String>, capacity: Option<String>) -> Option<String> {
        let args = payload(t);
        let is_map = con_name(t) == "HashMap";
        let s = args.get(if is_map { 2 } else { 1 })?.clone();
        if con_name(&s) == "std::RandomState" || !self.cx.is_user(&con_name(&s)) {
            return None;
        }
        let builder = builder.unwrap_or_else(|| self.default_of(&s));
        let make = self.cx.callee(&s, "build_hasher", &Vec::new())?;
        self.tables = true;
        let ht = self.cx.project(&s, "Hasher", None).map(|t| self.cx.full(&t))?;
        let body = self.hash_into("k", &args[0], "h", &ht);
        let done = match self.cx.callee(&ht, "finish", &Vec::new()) {
            Some(c) => self.name_ref(&c),
            None => "finish".to_string(),
        };
        let made = if self.cx.sigs[make.sig].rb.is_empty() { format!("s.{}", self.name_ref(&make)) } else { "Rust::DefaultHasher.new(s.k0, s.k1)".to_string() };
        let hash = format!("->(s, k; h) {{ h = {}; {}; h.{} }}", made, body, done);
        let cap = capacity.map(|c| format!(", {}", c)).unwrap_or_default();
        Some(format!("Rust::Hash{}.new({}, {}{})", if is_map { "Table" } else { "TableSet" }, builder, hash, cap))
    }

    // How something is added to a map or a set that is one half of a tuple, if what is in there already may go for it at once.
    pub(super) fn adder(&mut self, t: &Ty) -> Option<String> {
        let (call, held) = match con_name(t).as_str() {
            "HashMap" | "BTreeMap" => ("merge!", 2),
            "HashSet" | "BTreeSet" => ("merge", 1),
            _ => return None,
        };
        if !self.destructors || !self.needs_drop(t) {
            return None;
        }
        self.tidies = true;
        Some(format!("{}.{}", self.what_drops(&payload(t)[..held]), call))
    }

    // The collector as an argument for public_send: `:to_a`, or `[:unzip, :to_a, :to_set]`.
    // The same as something to pass along. `item` is what will be collected.
    pub(super) fn how(&mut self, t: &Ty, item: &Ty, line: usize) -> String {
        if (self.cx.is_user(&con_name(t)) || self.is_own_item(item) && self.from_iter(t, &con1("Iter", item.clone())).is_some()) && self.kind(t) == Kind::InPlace {
            // The program's own, which has an `extend` for one item after another.
            if let Some(c) = self.cx.callee(t, "extend", &vec![con1("Option", item.clone())]) {
                return format!("Rust::Filled.new({}) {{ |list, x| list.{}(Some[x]) }}", self.default_of(t), self.name_ref(&c));
            }
        }
        if let Some(add) = self.adder(t) {
            return format!("Rust::Filled.new({}) {{ |m, x| m{}([x]) }}", self.default_of(t), add);
        }
        self.how_named(t, item, line)
    }

    fn how_named(&mut self, t: &Ty, item: &Ty, line: usize) -> String {
        let s = self.collector(t, item, line);
        match s.find('(') {
            Some(at) => format!("[:{}, {}]", &s[..at], &s[at + 1..s.len() - 1]),
            None => format!(":{}", s),
        }
    }

    // Only the likes of `Result<Tokens, E>` use from_iter for what is inside; unzip extends.
    pub(super) fn how_within(&mut self, t: &Ty, item: &Ty, line: usize) -> String {
        if let Some(c) = self.from_iter(t, &con1("Iter", item.clone())) {
            let class = self.class_ref(t);
            return format!("->(all) {{ {}.{}(all) }}", class, self.name_ref(&c));
        }
        self.how_named(t, item, line)
    }

    // A String of these, with the room that std gives it.
    pub(super) fn text_of(&self, item: &Ty) -> &'static str {
        match con_name(item).as_str() {
            "char" => "to_text(:chars)",
            "String" | "Cow" if !matches!(self.cx.full(item), Ty::Ref(_)) => "to_text(:owned)",
            _ => "to_text(:texts)",
        }
    }

    pub(super) fn collector(&mut self, t: &Ty, item: &Ty, line: usize) -> String {
        if let Ty::Con(n, args) = t {
            let s = match n.as_str() {
                "BTreeMap" | "BTreeSet" if self.loud_order && self.has_loud_order(&args[0]) => {
                    self.trees = true;
                    let item = if n == "BTreeMap" { tuple(args.clone()) } else { args[0].clone() };
                    let (size, _) = self.bytes_of(&item);
                    let name = if n == "BTreeMap" { "to_btree_map_by" } else { "to_btree_set_by" };
                    return format!("{}({}, {}, {})", name, size, self.cx.is_copy(&item), !self.has_cells(&item));
                }
                "Vec" | "VecDeque" | "BinaryHeap" | "Rc" | "BTreeSet" | "BTreeMap" if self.asks_capacity => {
                    let item = if n == "BTreeMap" { tuple(args.clone()) } else if n == "Rc" { payload(&args[0])[0].clone() } else { args[0].clone() };
                    let (size, align) = self.bytes_of(&item);
                    let how = match n.as_str() {
                        "BinaryHeap" => "to_heap_of",
                        "Rc" => "to_rc_of",
                        "BTreeSet" => "to_btree_set_of",
                        "BTreeMap" => "to_btree_map_of",
                        "VecDeque" => "to_deque",
                        _ => "to_vec",
                    };
                    return format!("{}({}, {})", how, size, align);
                }
                "Vec" | "VecDeque" | "LinkedList" => "to_a",
                "HashMap" | "HashSet" => match self.table(t, None, None) {
                    Some(new) => return format!("fill({})", new),
                    None if self.asks_capacity => if n == "HashMap" { "to_hash_map" } else { "to_hash_set" },
                    None => if n == "HashMap" { "to_h" } else { "to_set" },
                },
                "BTreeMap" => "to_btree_map",
                "BTreeSet" => "to_btree_set",
                "BinaryHeap" => "to_heap",
                "String" if self.own_ways => self.text_of(item),
                "String" => "to_string",
                "Rc" => "to_rc",
                "()" => "to_unit",
                "Cow" => {
                    // (Always one that owns.)
                    let held = &args[args.len() - 1];
                    let own = if is_slice(held) { con1("Vec", payload(held)[0].clone()) } else { con("String") };
                    return format!("to_cow({})", self.how(&own, item, line));
                }
                "tuple" => {
                    let parts: Vec<String> = args.iter().zip(payload(item)).map(|(a, x)| self.how(a, &x, line)).collect();
                    return format!("unzip({})", parts.join(", "));
                }
                "Result" => return format!("try_collect(Ok, {})", self.how_within(&args[0], &payload(item)[0], line)),
                "Option" => return format!("try_collect(Some, {})", self.how_within(&args[0], &payload(item)[0], line)),
                _ => die(line, &format!("cannot collect into `{}`", show(t))),
            };
            return s.to_string();
        }
        die(line, "cannot tell what to collect into; add an annotation")
    }

    // What goes between lists: a `&T` as a list of one, a `&[T]` as it is.
    fn separator(&mut self, sep: &Expr) -> String {
        let t = self.cx.exact(&self.cx.types[sep.id]);
        let list = is_slice(unborrowed(&t)) && unboxed(&t).is_none(); // or one of the items, which may be a list, too
        let s = self.val(sep);
        if list { s } else { format!("[{}]", s) }
    }
}

fn whose_one(c: &Callee) -> String {
    let args: Vec<String> = c.args.iter().map(show).collect();
    format!("one item at most: {}|{}|{}", c.sig, args.join(","), show(&c.self_ty))
}
