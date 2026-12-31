// Assignments, and the cells that a `&mut` needs. Whether one expression might change what another one reads.
use super::*;

// The two lambdas of a reference to a variable. The variable may be called `new` itself.
pub fn get_and_set(name: &str) -> String {
    let new = if name.contains("new") { "now" } else { "new" };
    format!("-> {{ {} }}, ->({}) {{ {} = {} }}", name, new, name, new)
}

impl Gen {
    // `&mut place`, or the cell behind a place that Ruby cannot mutate.
    pub(super) fn mutref(&mut self, e: &Expr) -> String {
        let e = self.inner_place(e);
        if matches!(&e.kind, ExprKind::Index(_, _)) { self.sited(e, &|g| g.mutref_to(e)) } else { self.mutref_to(e) }
    }

    pub(super) fn mutref_to(&mut self, e: &Expr) -> String {
        self.mark_written(e);
        let t = self.place_ty(e);
        if is_any(&t) {
            return self.hold(e);
        }
        if self.boxes_value(e) && !self.borrowing {
            self.box_moves(e);
        }
        if self.cx.low && self.kind(&t) == Kind::Value && !matches!(&e.kind, ExprKind::Closure(_, _, _)) && self.needs_spot(e, &t) {
            let outer = std::mem::replace(&mut self.lending, true);
            let cell = format!("{}.cell", self.place(e, true));
            self.lending = outer;
            return cell;
        }
        if let ExprKind::Index(base, i) = &e.kind {
            if cuts(&self.ty(i)) && self.cx.calls.get(&e.id).is_none() {
                let s = self.base(base, e.id);
                let k = self.slice_range(i);
                return format!("{}.slice_mut({})", atom(&s), strip_parens(&k));
            }
        }
        if let ExprKind::Unary(op, inner) = &e.kind {
            if op == "*" && self.is_boxed(inner) {
                return self.mutref(inner);
            }
            if op == "*" {
                let boxed = self.exact_ty(inner);
                if is_mark(&boxed, "Box") && matches!(peel(&boxed), Ty::Ref(_) | Ty::RefMut(_)) {
                    return self.mutref(inner); // what is in the Box is a reference, and the place of that is wanted
                }
                match self.own_ty(inner) {
                    Ty::RefMut(_) | Ty::Ref(_) => return self.hold(inner),
                    Ty::Con(n, _) if n == "*ptr" => return format!("{}.live", atom(&self.hold(inner))),
                    Ty::Con(n, _) if is_guard(&n) || leads_on(&n) || n == "Lazy" || n == "ManuallyDrop" || n == HELD => {
                        let s = self.hold(inner);
                        return if self.kind(&t) == Kind::InPlace { format!("{}.v", atom(&s)) } else { s };
                    }
                    other => {
                        if let Some(c) = self.cx.deref_callee(&other, "deref_mut") {
                            let s = self.hold(inner);
                            return format!("{}.{}", atom(&s), self.name_ref(&c));
                        }
                    }
                }
                if self.kind(&t) != Kind::InPlace {
                    return self.mutref(inner);
                }
            }
        }
        if self.kind(&t) == Kind::InPlace {
            return self.hold(e);
        }
        match &e.kind {
            ExprKind::Field(base, name) if is_range(&self.chain_end(e.id)) => {
                let read = self.expr(e);
                let new = if read.contains("new") { "now" } else { "new" };
                let write = self.assign_bound(base, name, new);
                format!("Rust::Ref.new(-> {{ {} }}, ->({}) {{ {} }})", read, new, write)
            }
            ExprKind::Field(base, name) => {
                let s = self.base(base, e.id);
                format!("{}.ref_at({})", atom(&s), field_key(name))
            }
            ExprKind::Index(base, i) => {
                if self.cx.calls.get(&e.id).is_some() {
                    return self.index_mut(e, base, i);
                }
                let s = self.base(base, e.id);
                let k = self.rv(i);
                let deque = con_name(&self.chain_end(e.id)) == "VecDeque";
                let how = if deque { "pick_ref" } else if self.is_there(base, i) { "ref_at" } else { "fetch_ref" };
                format!("{}.{}({})", atom(&s), how, k)
            }
            ExprKind::Path(_) => {
                let n = self.expr(e);
                if n == "me" {
                    return n;
                }
                if !is_word(&n) || n.starts_with(|c: char| c.is_uppercase()) {
                    return format!("Rust::Cell.temp({})", n); // a constant: `&mut None`
                }
                self.keep_name(&n);
                format!("Rust::Ref.new({})", get_and_set(&n))
            }
            _ => {
                let s = self.hold(e);
                match self.kept_in(&s) {
                    Some(tmp) => format!("{}; Rust::Ref.new({}))", &s[..s.len() - 1], get_and_set(tmp)),
                    None => format!("Rust::Cell.temp({})", s),
                }
            }
        }
    }

    // `f(&mut Some(x))`: what is dropped in the end is what is there by then, so the reference has to lead to the variable
    // that `hold` has put this in.
    pub fn kept_in<'a>(&self, s: &'a str) -> Option<&'a str> {
        if s != self.kept {
            return None;
        }
        Some(s.strip_prefix('(')?.split_once(" = ")?.0)
    }

    pub fn index_mut(&mut self, e: &Expr, base: &Expr, i: &Expr) -> String {
        let owner = self.cx.calls[&e.id].self_ty.clone();
        let mut owner = self.cx.full_own(&owner);
        while let Ty::Ref(x) | Ty::RefMut(x) = owner {
            owner = *x;
        }
        let it = self.own_ty(i);
        match self.cx.callee(&owner, "index_mut", &vec![it]) {
            Some(c) if self.uses_me(&c) => {
                // An enum's `&mut self` is the cell that it lives in.
                let chain = self.cx.chains.get(&e.id).cloned().unwrap_or(Vec::new());
                let cell = self.as_written(e.id, &|g| g.cell_at(base, &chain));
                let k = self.val(i);
                let (x, me) = (free_name("x", &k), free_name("me", &k));
                format!("{}({}) {{ |{}, {}| {}.{}({}, {}) }}", crate::program::on(&c), cell, x, me, x, self.name_ref(&c), me, k)
            }
            Some(c) => {
                let s = self.base(base, e.id);
                let k = self.val(i);
                format!("{}.{}({})", atom(&s), self.name_ref(&c), k)
            }
            None => die(e.line, "this type implements Index but not IndexMut"),
        }
    }

    pub fn assign(&mut self, target: &Expr, v: &str) -> String {
        if matches!(&target.kind, ExprKind::Index(_, _)) { self.sited(target, &|g| g.assign_to(target, v)) } else { self.assign_to(target, v) }
    }

    pub(super) fn assign_to(&mut self, target: &Expr, v: &str) -> String {
        let target = self.inner_place(target);
        self.mark_written(target);
        // What is in there now may be cut in pieces, what comes is whole.
        let cuts = self.cuts_before(target);
        let gone = if self.unseen.is_empty() { Vec::new() } else { self.leaks_before(target) };
        let spare = if gone.iter().any(|l| !l.moved.is_empty()) { self.temp() } else { String::new() };
        let t = self.place_ty(target);
        let drops = self.needs_drop(&t);
        // Assigning over a value drops the old one, after the new one has been computed. If that panics, the new
        // one is in place all the same.
        let waiting = v.strip_prefix("Rust.moved(").and_then(|v| v.split_once(", ")).map(|(tmp, _)| tmp.to_string()).filter(|tmp| self.operands.contains(tmp));
        // Who points into an enum here wants to see what comes.
        // (Who has the address of something in a Cell may keep it, whichever way the new one gets there.)
        let cells = self.cx.low && self.has_cells(&t);
        let follows = self.cx.low && (cells || (self.whole.contains(&target.id) || matches!(&target.kind, ExprKind::Field(base, _) if self.through_raw(base))) && self.has_parts(&t)) && match &target.kind {
            ExprKind::Path(p) => self.has_parts(&t) && self.seen_at.contains(&target.id) || cells && self.is_static(p),
            ExprKind::Field(base, _) => cells || self.repeatable(base),
            ExprKind::Unary(_, inner) => !is_con(&self.own_ty(inner), "*ptr") && (cells || self.repeatable(inner)), // (`Mem#put` does it for a pointer)
            _ => false,
        };
        if follows {
            self.poke(&self.exact_ty(target));
        }
        // (Of what is not in a variable only the numbers in it are looked after, which takes no layout. A pointer to anything else in it
        // may only be used if that is in a Cell.)
        let layout = if follows && (matches!(target.kind, ExprKind::Path(_)) || self.has_cells(&t)) { format!(", {}", self.type_ref(&self.exact_ty(target))) } else { String::new() };
        // (What is dropped is taken apart by that, so the runtime has to look before.)
        let by_pointer = self.cx.low && self.has_cells(&t) && matches!(&target.kind, ExprKind::Unary(op, inner) if op == "*" && is_con(&self.own_ty(inner), "*ptr"));
        let typed = if by_pointer && drops { format!(", {}", self.type_ref(&self.exact_ty(target))) } else { layout.clone() };
        let over = |old: &str, place: &str| if follows && !drops {
            format!("Rust::Mem.follow({}, {}{})", v, old, layout)
        } else if drops {
            let v = &if follows && typed.is_empty() { format!("Rust::Mem.follow({}, {}{})", v, old, layout) } else { v.to_string() };
            let old = &if cuts.is_empty() { old.to_string() } else { format!("({}{})", cuts, old) };
            let old = &if gone.is_empty() { old.to_string() } else { without(old, &gone, &spare) };
            let new = free_name("new", place);
            // Working out the old one may panic, and the new one is still ours then.
            if let Some(tmp) = &waiting {
                return format!("Rust.moved(Rust.swap_in({}, {}{}) {{ |{}| {} = {}; {} = nil }}, {} = nil)", tmp, old, typed, new, place, new, tmp, tmp);
            }
            format!("Rust.swap_in({}, {}{}) {{ |{}| {} = {} }}", v, old, typed, new, place, new)
        } else {
            v.to_string()
        };
        match &target.kind {
            ExprKind::Path(p) if p.segs[0] == "_" => if drops { self.drop_value(v, &t) } else { v.to_string() },
            ExprKind::Path(_) => {
                let s = self.expr(target);
                self.iters.remove(&s);
                if s == "me" {
                    return format!("me.v = {}", over("me.v", "me.v"));
                }
                // Where things have addresses, what comes is where the old one was, unless that has gone and lives on somewhere else.
                if self.cx.low && (self.whole.contains(&target.id) && self.stays_put(&self.exact_ty(target)) || self.seen_at.contains(&target.id) && self.can_stay(&self.exact_ty(target))) {
                    let v = self.once_known(&s, v, &cuts, &gone);
                    return self.move_in(&s, &v, &t);
                }
                let seen = self.empty.contains(&target.id) || self.seen_at.contains(&target.id) && is_map(&t);
                if self.cx.low && seen && self.can_leave(&self.exact_ty(target)) {
                    let new = free_name("new", &s);
                    let more = if is_heap(&t) { ", true" } else { "" };
                    let v = self.once_known(&s, v, &cuts, &gone);
                    return format!("{} = Rust.put({}, {}{}) {{ |{}| {} = {} }}", s, v, s, more, new, s, new);
                }
                format!("{} = {}", s, over(&s, &s))
            }
            ExprKind::Unary(op, inner) if op == "*" && self.is_boxed(inner) => self.assign(inner, v),
            ExprKind::Unary(op, inner) if op == "*" => {
                let it = self.own_ty(inner);
                match &it {
                    Ty::RefMut(t) => {
                        if let (true, Ty::RefMut(whole)) = (self.cx.low, self.exact_ty(inner)) {
                            if is_mark(&whole, "Box") && self.kind(t) == Kind::InPlace {
                                self.box_seen(&format!(".*{}", show(&unbox(&whole))), Seen::Moved);
                            }
                        }
                        let s = self.hold(inner);
                        match self.kind(t) {
                            Kind::Value if drops && !follows => format!("Rust.reset({}, {})", s, v),
                            Kind::Value => format!("{}.v = {}", atom(&s), over(&format!("{}.v", atom(&s)), &format!("{}.v", atom(&s)))),
                            Kind::InPlace => self.move_in(&s, v, t),
                        }
                    }
                    Ty::Con(n, _) if n == "*ptr" => {
                        let s = self.hold(inner);
                        if drops && !self.repeatable(inner) {
                            let tmp = self.temp();
                            return format!("({} = {}).v = {}", tmp, s, over(&format!("{}.v", tmp), &format!("{}.v", tmp)));
                        }
                        format!("{}.v = {}", atom(&s), over(&format!("{}.v", atom(&s)), &format!("{}.v", atom(&s))))
                    }
                    Ty::Con(n, _) if is_guard(&n) || leads_on(&n) || n == "Lazy" || n == "ManuallyDrop" || n == HELD => {
                        let s = self.hold(inner);
                        if drops && !is_word(&s) {
                            return format!("Rust.reset({}, {})", s, v);
                        }
                        format!("{}.v = {}", atom(&s), over(&format!("{}.v", atom(&s)), &format!("{}.v", atom(&s))))
                    }
                    other => {
                        if let Some(c) = self.cx.deref_callee(other, "deref_mut") {
                            let s = self.hold(inner);
                            let place = format!("{}.{}", atom(&s), self.name_ref(&c));
                            return match self.kind(&t) {
                                Kind::InPlace => self.move_in(&place, v, &t),
                                Kind::Value if drops => format!("Rust.reset({}, {})", place, v),
                                Kind::Value => format!("{}.v = {}", place, v),
                            };
                        }
                        self.assign(inner, v)
                    }
                }
            }
            ExprKind::Field(base, name) if is_range(&self.chain_end(target.id)) => self.assign_bound(base, name, v),
            ExprKind::Field(base, name) => {
                self.live = self.through_raw(base);
                let mut s = self.base(base, target.id);
                let mut again = s.clone();
                if (drops || follows) && !self.repeatable(base) {
                    again = self.temp();
                    s = format!("({} = {})", again, s);
                }
                if con_name(&self.chain_end(target.id)) == "tuple" {
                    return format!("{}[{}] = {}", atom(&s), &name[1..], over(&format!("{}[{}]", atom(&again), &name[1..]), &format!("{}[{}]", atom(&again), &name[1..])));
                }
                if self.is_union(&self.chain_end(target.id)) {
                    let t = self.exact_ty(target);
                    return format!("{}.store({}, {})", atom(&s), self.type_ref(&t), v);
                }
                let f = ident(name);
                if s == "self" {
                    return format!("@{} = {}", f, over(&format!("@{}", f), &format!("@{}", f)));
                }
                let old = self.read_field(&again, name, &self.chain_end(target.id));
                format!("{}.{} = {}", atom(&s), f, over(&old, &format!("{}.{}", atom(&again), f)))
            }
            ExprKind::Index(base, i) => {
                if self.cx.calls.get(&target.id).is_some() {
                    let r = self.index_mut(target, base, i);
                    return match self.kind(&t) {
                        Kind::InPlace => self.move_in(&r, v, &t),
                        Kind::Value if drops => format!("Rust.reset({}, {})", r, v),
                        Kind::Value => format!("{}.v = {}", r, v),
                    };
                }
                let s = self.base(base, target.id);
                let k = self.rv(i);
                let set = if con_name(&self.chain_end(target.id)) == "VecDeque" { "put_at" } else { "set" };
                let (mut s, mut k, mut v) = (s, k, v.to_string());
                let led = self.cx.low && self.has_cells(&t);
                if led && !drops {
                    // As for a field: whoever points into the old one sees the new one.
                    let (list, at) = (self.temp(), self.temp());
                    v = format!("Rust::Mem.follow_at({}, {}, {}, {}{})", list, at, v, self.type_ref(&self.exact_ty(target)), if set == "set" { "" } else { ", :pick" });
                    (s, k) = (format!("({} = {})", list, s), format!("({} = {})", at, strip_parens(&k)));
                }
                if drops {
                    let of = if led { self.type_ref(&self.exact_ty(target)) } else { "nil".to_string() };
                    let more = if set != "set" { format!(", {}, :pick, :put_at", of) } else if led { format!(", {}", of) } else { String::new() };
                    return format!("Rust.trade_in({}, {}, {}{})", s, k, v, more);
                }
                if set == "set" && self.is_there(base, i) {
                    return format!("{}[{}] = {}", atom(&s), strip_parens(&k), v);
                }
                format!("{}.{}({}, {})", atom(&s), set, k, v)
            }
            ExprKind::Tuple(items) | ExprKind::Array(items, _) => {
                let tmp = self.temp();
                let mut parts = vec![format!("{} = {}", tmp, v)];
                let mut rest = Vec::new();
                let t = Ty::Con("tuple".to_string(), items.iter().map(|x| self.own_ty(x)).collect());
                if self.needs_drop(&t) {
                    // Should dropping an old value panic, those that have not been assigned yet are dropped, too.
                    self.temps.push(tmp.clone());
                    self.on_exit(&tmp, &t);
                }
                let take = |i: usize, moves: bool| if moves { format!("{}.move_out({})", tmp, i) } else { format!("{}[{}]", tmp, i) };
                for (i, x) in items.iter().enumerate() {
                    let blank = match &x.kind {
                        ExprKind::Path(p) => p.segs[0] == "_",
                        _ => false,
                    };
                    if !blank {
                        let moves = self.needs_drop(&self.own_ty(x));
                        parts.push(self.assign(x, &take(i, moves)));
                    } else {
                        let t = self.own_ty(x);
                        if self.needs_drop(&t) {
                            rest.push(self.drop_value(&take(i, true), &t));
                        }
                    }
                }
                parts.extend(rest);
                parts.join("\n")
            }
            _ => die(target.line, "cannot assign to this expression"),
        }
    }

    // Something new in an object that stays the one it is.
    fn move_in(&mut self, place: &str, v: &str, t: &Ty) -> String {
        let heap = self.cx.low && is_heap(t);
        if self.needs_drop(t) {
            format!("Rust.overwrite({}, {}{})", place, v, if heap { ", true" } else { "" })
        } else if heap {
            format!("Rust.move_in({}, {})", place, v)
        } else if self.cx.low && !self.stays_put(t) {
            format!("Rust.renew({}, {})", place, v)
        } else {
            format!("{}.replace({})", atom(place), v)
        }
    }

    // The value v, and once that is there, what has to be done to the old one in `place` before it is dropped.
    fn once_known(&mut self, place: &str, v: &str, cuts: &str, gone: &[Lost]) -> String {
        if cuts.is_empty() && gone.is_empty() {
            return v.to_string();
        }
        let tmp = self.temp();
        let leaks: String = gone.iter().map(|l| l.taken_from(place, false)).collect();
        format!("({} = {}; {}{}{})", tmp, v, cuts, leaks, tmp)
    }

    // Is a variable of this type an object with what is in it, and not only a pointer to that?
    fn stays_put(&self, t: &Ty) -> bool {
        let name = con_name(t);
        self.kind(t) == Kind::InPlace && !is_mark(t, "Box") && (["tuple", "Array", "Vec", "String"].contains(&name.as_str()) || self.cx.structs.contains_key(&name) && self.cx.is_user(&name))
    }

    // Is this an enum that has something in it?
    fn has_parts(&self, t: &Ty) -> bool {
        let name = con_name(t);
        !is_borrow(t) && (["Option", "Result", "Poll", "Bound", "ControlFlow"].contains(&name.as_str()) || self.cx.enums.get(&name).is_some_and(|e| e.variants.iter().any(|v| !v.fields.is_empty())))
    }

    // Can what is in a variable of this type go, and leave the place behind for something else?
    pub(super) fn can_leave(&self, t: &Ty) -> bool {
        self.kind(t) == Kind::InPlace && !is_mark(t, "Box")
    }

    // Does this variable's value leave there, while somebody has the address and something else comes later?
    pub(super) fn leaves(&mut self, id: usize, root: Option<usize>) -> bool {
        let is = root.is_some_and(|r| self.leaving.contains(&(id, r)));
        if is {
            self.vacated.insert(id);
        }
        is || root.is_some_and(|r| self.behind.contains(&(id, r)))
    }

    // What nobody saw to would be written over by what comes, wherever it is by then.
    pub(super) fn check_vacated(&self, line: usize) {
        let unseen = self.leaving.iter().map(|(id, _)| *id).filter(|id| !self.vacated.contains(id));
        if unseen.into_iter().any(|id| self.can_leave(&self.cx.exact(&self.cx.types[id]))) {
            die(line, "a pattern takes all of a variable that somebody has the address of, and then something else comes there");
        }
    }

    // Can something else take its place, with all that it is?
    fn can_stay(&self, t: &Ty) -> bool {
        self.can_leave(t) && !is_map(t)
    }

    // Ruby's ranges never change: `r.start = x` makes a new one.
    pub(super) fn assign_bound(&mut self, base: &Expr, name: &str, v: &str) -> String {
        let old = self.rv(base);
        let t = self.own_ty(base);
        if self.needs_drop(&strip(&t)) {
            return format!("Rust.drop({}.trade(:{}, {}))", atom(&old), name, v);
        }
        let new = format!("{}.with_{}({})", atom(&old), name, v);
        match self.own_ty(base) {
            Ty::RefMut(_) => {
                let cell = self.hold(base);
                format!("{}.v = {}", atom(&cell), new)
            }
            _ => self.assign(base, &new),
        }
    }

    pub fn chain_end(&self, id: usize) -> Ty {
        match self.cx.chains.get(&id) {
            Some(c) => self.cx.full(&c[c.len() - 1]),
            None => unit(),
        }
    }

    // `(*p).a.b`, for a raw p.
    pub(super) fn through_raw(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Field(base, _) => self.cx.chains.get(&e.id).map(|c| c.len() == 1).unwrap_or(false) && self.through_raw(base),
            ExprKind::Unary(op, inner) => op == "*" && self.cx.low && is_mark(&self.exact_ty(inner), "*ptr"),
            _ => false,
        }
    }

    pub(super) fn is_union(&self, t: &Ty) -> bool {
        self.cx.structs.get(&con_name(t)).map(|s| s.is_union).unwrap_or(false)
    }

    pub(super) fn read_field(&mut self, s: &str, name: &str, owner: &Ty) -> String {
        if is_range(owner) {
            return format!("{}.{}", atom(s), if name == "start" { "begin" } else { "end" });
        }
        let f = ident(name);
        if s == "self" {
            return format!("@{}", f);
        }
        let method = |n: &str| !self.cx.lookup(owner, n).is_empty();
        if method(name) || f != name && (method(&f) || method(name.trim_start_matches("r#"))) || is_object_method(&f) {
            return format!("{}.instance_variable_get(:@{})", atom(s), f);
        }
        format!("{}.{}", atom(s), f)
    }

    pub(super) fn assignment(&mut self, e: &Expr, op: &str, a: &Expr, b: &Expr) -> String {
        if op != "=" {
            return self.compound(e, op, a, b);
        }
        if matches!(&a.kind, ExprKind::Path(p) if p.segs[0] == "_") && self.is_place(b) {
            return self.expr(b); // like `let _ = x`, this moves nothing
        }
        if let Some(s) = self.swapped(a, b) {
            return s;
        }
        let v = self.val(b);
        let variable = matches!(&a.kind, ExprKind::Path(p) if self.variable(p).is_some());
        // If both go wrong, the value does so first.
        let both = matches!(&a.kind, ExprKind::Index(_, i) if self.overflows(i)) && self.overflows(b);
        // So does anything on the way to the place. (Whether that itself is there, Ruby asks last, too.)
        let place = self.inner_place(a);
        let both = both || self.shows(b) && match &place.kind {
            ExprKind::Index(l, i) => self.can_fail(l) || self.can_fail(i),
            _ => self.can_fail(place),
        };
        if variable || !both && self.simple_place(a) && !self.disturbs(b) && !(self.is_global(a) && self.reaches_out(b)) || !both && self.repeatable(b) && !self.disturbs(a) {
            return self.assign(a, &v);
        }
        // Rust works out the new value before it looks at where to put it.
        let tmp = self.temp();
        let t = self.own_ty(b);
        if self.destructors && may_quit(a, &self.risky) && (matches!(t, Ty::Con(_, _)) || matches!(t, Ty::Fn(_, _)) && !self.is_idle_code(b.id)) && self.needs_drop(&t) {
            self.on_exit(&tmp, &t);
            self.operands.insert(tmp.clone());
            let v = format!("{} = {}", tmp, v);
            return format!("{}\n{}", v, self.assign(a, &format!("Rust.moved({}, {} = nil)", tmp, tmp)));
        }
        format!("{} = {}\n{}", tmp, v, self.assign(a, &tmp))
    }

    // `mem::replace(&mut self.x, y)` and the like, for variables and fields: no need of a cell, nor to copy what is
    // in a list. (Pointers into a list would have to move along with it.)
    pub(super) fn trade_places(&mut self, name: &str, args: &Vec<Expr>) -> Option<String> {
        let mut places = Vec::new();
        for a in &args[..if name == "swap" { 2 } else { 1 }] {
            let ExprKind::Ref(true, x) = &a.kind else {
                return None;
            };
            let named = |x: &Expr| matches!(&x.kind, ExprKind::Path(p) if p.segs.len() == 1 && (p.is_self() || self.variable(p).is_some()));
            let mut at = &**x;
            while let ExprKind::Field(b, _) = &at.kind {
                at = b;
            }
            let t = self.own_ty(x);
            if self.cx.expect.get(&a.id).is_some_and(|want| *self.cx.root(want) != *self.cx.root(&self.cx.types[a.id]) && show(&self.cx.full(want)) != show(&self.own_ty(a))) {
                return None; // `mem::swap::<T>(&mut guard, ..)`, that is, `&mut *guard`
            }
            if !named(at) || !self.simple_place(x) || matches!(t, Ty::Ref(_) | Ty::RefMut(_)) || self.cx.low && self.kind(&t) != Kind::Value {
                return None;
            }
            places.push(&**x);
        }
        let t = self.own_ty(places[0]);
        let tracks = std::mem::replace(&mut self.tracks, false); // nothing is dropped here
        let to: Vec<String> = places.iter().map(|x| self.assign(x, "?")).collect();
        self.tracks = tracks;
        let to: Vec<&str> = to.iter().filter_map(|s| s.strip_suffix(" = ?")).filter(|s| s.chars().all(|c| c.is_ascii_alphanumeric() || "@_.".contains(c))).collect();
        if to.len() != places.len() {
            return None;
        }
        let old: Vec<String> = places.iter().map(|x| self.expr(x)).collect();
        if name == "swap" {
            return Some(format!("({}, {} = {}, {})", to[0], to[1], old[1], old[0]));
        }
        let new = if name == "take" { self.default_of(&t) } else { self.val(&args[1]) };
        let tmp = self.temp();
        Some(format!("({} = {}; {} = {}; {})", tmp, old[0], to[0], new, tmp))
    }

    // `(a, b) = (b, a + b)`, for variables and the fields of self.
    pub(super) fn swapped(&mut self, a: &Expr, b: &Expr) -> Option<String> {
        let (ExprKind::Tuple(to), ExprKind::Tuple(from)) = (&a.kind, &b.kind) else {
            return None;
        };
        if to.len() != from.len() || to.len() < 2 || self.any_drop && to.iter().any(|x| self.needs_drop(&self.own_ty(x))) || to.iter().any(|x| matches!(&x.kind, ExprKind::Path(p) if p.segs[0] == "_")) {
            return None;
        }
        if !to.iter().all(|x| matches!(&x.kind, ExprKind::Path(_)) || matches!(&x.kind, ExprKind::Field(s, _) if matches!(&s.kind, ExprKind::Path(p) if p.is_self()))) {
            return None;
        }
        let mut names = Vec::new();
        for x in to {
            let s = self.assign(x, "?");
            let name = s.strip_suffix(" = ?").filter(|n| is_word(n.trim_start_matches('@')))?;
            names.push(name.to_string());
        }
        let vals = self.vals(from);
        if vals.iter().any(|v| v.contains('\n')) {
            return None;
        }
        Some(format!("{} = {}", names.join(", "), vals.join(", ")))
    }

    pub(super) fn compound(&mut self, e: &Expr, op: &str, a: &Expr, b: &Expr) -> String {
        if let Some(c) = self.cx.calls.get(&e.id).cloned() {
            let c = self.cx.close(&c);
            self.lend_copies(&c, &[b], Some(a));
            let rhs = self.val(b);
            let name = self.name_ref(&c);
            if self.uses_me(&c) {
                let cell = self.mutref(a);
                let (x, me) = (free_name("x", &rhs), free_name("me", &rhs));
                return format!("{}({}) {{ |{}, {}| {}.{}({}, {}) }}", crate::program::on(&c), cell, x, me, x, name, me, rhs);
            }
            self.mark_written(a);
            let s = self.rv(a);
            return format!("{}.{}({})", atom(&s), name, rhs);
        }
        if matches!(&self.cx.types[a.id], Ty::Tag(_, _)) && !self.repeatable(b) && !self.simple_place(a) {
            // Where the type is a parameter, rustc does not know that it is a number, and goes from left to right.
            let r = self.mutref(a);
            let rhs = self.rv(b);
            let t = self.ty(a);
            let cur = free_name("cur", &rhs);
            return format!("{}.update {{ |{}| {} }}", atom(&r), cur, self.arith(&op[..op.len() - 1], &cur, &rhs, &t));
        }
        let mut rhs = if op == "+=" { self.added(a, b) } else { self.rv(b) };
        let mut first = String::new();
        // An operator of numbers works out its right side first, any other its left. A number that is a
        // `T` around here, or added by reference, is any other.
        let number = |t: &Ty| matches!(self.cx.full(t), Ty::Con(n, _) if is_int(&n) || is_float(&n) || n == "bool") && self.cx.tag_of(t).is_none();
        let numbers = number(&self.cx.types[a.id]) && number(&self.cx.types[b.id]);
        let early = !self.repeatable(b) && (!self.simple_place(a) || self.disturbs(b) || self.is_global(a) && self.reaches_out(b));
        let early = early || numbers && self.can_fail(a) && self.shows(b);
        if early && (numbers || jumps(b)) && con_name(&self.ty(a)) != "String" {
            let tmp = self.temp();
            first = format!("{} = {}\n", tmp, rhs);
            rhs = tmp;
        }
        let safe = self.is_safe(&op[..op.len() - 1], a, b);
        if let ExprKind::Unary(_, inner) = &a.kind {
            if matches!(&inner.kind, ExprKind::Method(_, name, _, _) if name.starts_with("or_")) {
                let cell = self.mutref(a);
                if let Some((map, key, value)) = self.counted_in(a, &op[..op.len() - 1], b, &cell) {
                    if self.asks_capacity {
                        // The map has to know when it grows.
                        let t = self.ty(a);
                        let cur = free_name("cur", &rhs);
                        let sum = self.arith(&op[..op.len() - 1], &cur, &rhs, &t);
                        return format!("{}{}.renew({}, {}) {}", first, map, key, value, braces(&cur, &sum));
                    }
                    let mut k = key.clone();
                    if !is_word(&key) && !is_digits(&key) {
                        k = self.temp();
                        first.push_str(&format!("{} = {}\n", k, key));
                    }
                    let t = self.ty(a);
                    let sum = self.arith(&op[..op.len() - 1], &format!("({}[{}] || {})", map, k, value), &rhs, &t);
                    return format!("{}{}[{}] = {}", first, map, k, sum);
                }
            }
        }
        let s = self.compound_op(a, op, &rhs, safe);
        format!("{}{}", first, s)
    }

    pub(super) fn compound_op(&mut self, a: &Expr, op: &str, rhs: &str, safe: bool) -> String {
        let rhs = rhs.to_string();
        let t = self.ty(a);
        let bin = &op[..op.len() - 1];
        if con_name(&t) == "Cow" {
            let s = self.rv(a);
            return self.assign(a, &format!("{} + {}", atom(&s), atom(&rhs)));
        }
        if con_name(&t) == "String" {
            let s = self.rv(a);
            return format!("{} << {}", atom(&s), atom(&rhs));
        }
        let simple = match &a.kind {
            ExprKind::Path(_) => true,
            ExprKind::Field(base, _) => self.repeatable(base),
            ExprKind::Index(base, i) => self.repeatable(base) && self.repeatable(i) && self.cx.calls.get(&a.id).is_none(),
            ExprKind::Unary(_, inner) => match &inner.kind {
                ExprKind::Path(_) => true,
                _ => false,
            },
            _ => false,
        };
        if !simple || self.runs_deref(a) {
            let r = self.mutref(a);
            let cur = free_name("cur", &rhs);
            return format!("{}.update {{ |{}| {} }}", atom(&r), cur, self.arith_of(bin, &cur, &rhs, &t, safe));
        }
        let cur = self.rv(a);
        let v = self.arith_of(bin, &cur, &rhs, &t, safe);
        if let (ExprKind::Path(_), Ty::RefMut(_)) = (&a.kind, self.own_ty(a)) {
            let n = self.expr(a);
            return format!("{}.v = {}", n, v);
        }
        self.assign(a, &v)
    }

    // Does going through these items run code of the program's own?
    pub(super) fn works(&self, items: &Expr) -> bool {
        let mut any = self.cx.is_user(&con_name(&self.ty(items)));
        walk(items, &mut |x| any = any || matches!(&x.kind, ExprKind::Closure(_, _, _)));
        any || matches!(&items.kind, ExprKind::Path(_) | ExprKind::Field(_, _)) && is_con(&self.ty(items), "Iter")
    }

    // Does this look at a variable?
    pub(super) fn reads(&self, e: &Expr) -> bool {
        let mut any = false;
        walk(e, &mut |x| any = any || matches!(&x.kind, ExprKind::Path(p) if p.is_self() || self.variable(p).is_some() || self.is_static(p)));
        any
    }

    // Might evaluating this change a variable?
    pub fn disturbs(&self, e: &Expr) -> bool {
        let mut any = false;
        walk(e, &mut |x| {
            any = any || match &x.kind {
                ExprKind::Assign(_, _, _) | ExprKind::Ref(true, _) | ExprKind::Await(_) => true,
                ExprKind::Method(recv, _, _, args) => {
                    self.cx.res.get(&x.id).map(|r| self.cx.sigs[r.callee.sig].self_kind == SelfKind::Mut).unwrap_or(false) || self.may_change(recv) || args.iter().any(|a| self.may_change(a))
                }
                ExprKind::Call(f, args) => self.may_change(f) || args.iter().any(|a| self.may_change(a)),
                _ => false,
            };
        });
        any
    }

    // Whoever gets this can change something with it: a `&mut` or raw pointer, whatever holds one, and
    // closures, other than those written out right there.
    pub fn may_change(&self, e: &Expr) -> bool {
        let t = self.own_ty(e);
        if let Ty::Fn(_, _) = strip(&t) {
            return match &e.kind {
                ExprKind::Closure(_, _, _) => false,
                ExprKind::Path(p) => p.segs.len() == 1 && self.scopes.iter().any(|s| s.names.iter().any(|n| n.rust == p.segs[0])),
                _ => true,
            };
        }
        // (Most are asked about again and again.)
        match &t {
            Ty::RefMut(_) => true,
            Ty::Con(_, args) if args.is_empty() && !self.cx.is_user(&con_name(&t)) && !is_dyn(&t) => false,
            _ => self.remembered("change", &t, &|| self.leads_to_change(&t, &mut Vec::new())),
        }
    }

    pub(super) fn leads_to_change(&self, t: &Ty, seen: &mut Vec<String>) -> bool {
        match t {
            Ty::RefMut(_) => true,
            Ty::Ref(x) => self.leads_to_change(x, seen),
            Ty::Con(n, _) if n == "*ptr" || n == "NonNull" => true,
            Ty::Con(n, args) => {
                if args.iter().any(|a| self.leads_to_change(a, seen)) {
                    return true;
                }
                if !self.cx.is_user(n) || seen.contains(n) {
                    return false;
                }
                seen.push(n.clone());
                self.cx.field_types(t).iter().any(|f| self.leads_to_change(f, seen))
            }
            _ => false,
        }
    }

    // Is this in a `static`, or behind a raw pointer, where any function might get at it?
    pub fn is_global(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Path(p) => self.variable(p).is_none() && self.is_static(p),
            ExprKind::Unary(_, b) if is_con(&self.own_ty(b), "*ptr") => true,
            ExprKind::Field(b, _) | ExprKind::Unary(_, b) | ExprKind::Index(b, _) => self.is_global(b),
            _ => false,
        }
    }

    // Might evaluating this do something that can be seen from elsewhere?
    pub(super) fn reaches_out(&mut self, e: &Expr) -> bool {
        let mut any = self.disturbs(e) || jumps(e);
        walk(e, &mut |x| {
            any = any || match &x.kind {
                ExprKind::Method(_, _, _, _) => self.cx.res.get(&x.id).is_none_or(|r| self.cx.sigs[r.callee.sig].user),
                ExprKind::Call(f, _) => match self.cx.calls.get(&f.id) {
                    Some(c) => self.cx.sigs[c.sig].user,
                    None => !matches!(&f.kind, ExprKind::Path(p) if self.cx.ctor(&p.canon).is_some()),
                },
                ExprKind::Macro(name, _) => name != "vec" && name != "format",
                _ => false,
            };
        });
        any
    }

    // Might this be where a panic comes from? Not from an index that is known to be there.
    fn can_fail(&self, e: &Expr) -> bool {
        let mut any = false;
        walk(e, &mut |x| {
            any = any || match &x.kind {
                ExprKind::Index(l, i) if self.cx.calls.get(&x.id).is_none() => !self.is_there(l, i),
                _ => quits_here(x, &self.risky),
            };
        });
        any
    }

    // Could somebody tell whether this was worked out before a panic elsewhere?
    fn shows(&mut self, e: &Expr) -> bool {
        self.can_fail(e) || self.reaches_out(e)
    }

    pub fn simple_place(&self, e: &Expr) -> bool {
        let e = self.inner_place(e);
        match &e.kind {
            ExprKind::Path(_) => true,
            ExprKind::Field(b, _) | ExprKind::Unary(_, b) => !self.runs_deref(e) && self.simple_place(b),
            _ => self.repeatable(e),
        }
    }

    // Does getting there call a `deref` of the program's?
    pub(super) fn runs_deref(&self, e: &Expr) -> bool {
        let own = |t: &Ty| {
            let t = self.cx.full(t);
            self.cx.is_user(&con_name(&t)) && !matches!(t, Ty::Ref(_) | Ty::RefMut(_)) && self.cx.has_impl(&t, "Deref")
        };
        match &e.kind {
            ExprKind::Unary(op, x) => op == "*" && own(&self.cx.types[x.id]),
            ExprKind::Method(_, _, _, _) => self.cx.res.get(&e.id).is_some_and(|r| r.chain[..r.chain.len() - 1].iter().any(own)),
            _ => self.cx.chains.get(&e.id).is_some_and(|c| c[..c.len() - 1].iter().any(own)),
        }
    }

    // Nobody can tell whether this was worked out.
    pub(super) fn is_idle(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Ref(_, x) => self.is_idle(x),
            ExprKind::Str(_) | ExprKind::Closure(_, _, _) => true,
            ExprKind::Array(items, _) | ExprKind::Tuple(items) => items.iter().all(|x| self.is_idle(x)),
            _ => self.repeatable(e),
        }
    }

    // A method of the program's, whatever its name.
    pub fn is_own_method(&self, e: &Expr) -> bool {
        self.cx.res.get(&e.id).map(|r| self.cx.sigs[r.callee.sig].user).unwrap_or(true)
    }

    // Safe to write out twice: no calls, no temporaries.
    pub(super) fn repeatable(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Field(_, _) | ExprKind::Unary(_, _) | ExprKind::Index(_, _) | ExprKind::Method(_, _, _, _) if self.runs_deref(e) => false,
            ExprKind::Path(_) | ExprKind::Int(_, _) => true,
            ExprKind::Field(b, _) | ExprKind::Unary(_, b) | ExprKind::Cast(b, _) => self.repeatable(b),
            ExprKind::Index(a, b) => self.cx.calls.get(&e.id).is_none() && self.repeatable(a) && self.repeatable(b),
            ExprKind::Binary(_, a, b) => self.repeatable(a) && self.repeatable(b),
            ExprKind::Method(b, name, _, args) => name == "len" && args.is_empty() && self.repeatable(b) && !self.is_own_method(e),
            _ => false,
        }
    }
}

// See Rust.vacate.
pub(super) fn vacate(n: &str, t: &Ty) -> String {
    format!("Rust.vacate({}{}) {{ |left| {} = left }}", n, if is_heap(t) { ", true" } else { "" }, n)
}

// What is only a pointer to something, which goes where that goes.
pub(super) fn is_heap(t: &Ty) -> bool {
    ["Vec", "String", "VecDeque"].contains(&con_name(t).as_str())
}

// Where a copy has nothing in common with what it is a copy of, and may be large.
fn is_map(t: &Ty) -> bool {
    ["HashMap", "HashSet", "BTreeMap", "BTreeSet", "BinaryHeap", "LinkedList"].contains(&con_name(t).as_str())
}
