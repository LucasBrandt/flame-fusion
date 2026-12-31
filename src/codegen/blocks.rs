// Variables and their scopes, statements and blocks, and what is dropped at their ends.
use super::*;
use crate::captures::Use;

// What is in these variables, which are nil from then on. That they stand on the left first is for Ruby, which knows no
// variable before it has seen it assigned to: it may never have been, or only within a block.
pub(super) fn emptied(names: &[String]) -> String {
    let all = if names.len() == 1 { names[0].clone() } else { format!("[{}]", names.join(", ")) };
    format!("({}, * = {}, {}).last", names.join(", "), vec!["nil"; names.len()].join(", "), all)
}

// What the program may have written for an operator, or for `x op= y`.
pub(super) fn operators(op: &str) -> Vec<&'static str> {
    let both = |a, b| vec![a, b];
    match op.trim_end_matches('=') {
        "" | "!" | "<" | ">" => vec!["eq", "ne", "partial_cmp", "cmp", "lt", "le", "gt", "ge"],
        "+" => both("add", "add_assign"),
        "-" => both("sub", "sub_assign"),
        "*" => both("mul", "mul_assign"),
        "/" => both("div", "div_assign"),
        "%" => both("rem", "rem_assign"),
        "&" => both("bitand", "bitand_assign"),
        "|" => both("bitor", "bitor_assign"),
        "^" => both("bitxor", "bitxor_assign"),
        "<<" => both("shl", "shl_assign"),
        ">>" => both("shr", "shr_assign"),
        _ => Vec::new(),
    }
}

// Methods of std that look at all there is in something, whose method of the program's they call for that, and whether an
// Rc is no end to it.
pub(super) const LOOKERS: [(&str, &str, bool); 24] = [
    ("clone", "clone", false), ("cloned", "clone", false), ("to_vec", "clone", false), ("to_owned", "clone", false), ("resize", "clone", false), ("extend_from_slice", "clone", false),
    ("unwrap_or_clone", "clone", false), ("make_mut", "clone", false), ("to_string", "fmt", true), ("eq", "eq", true), ("ne", "eq", true), ("contains", "eq", true), ("starts_with", "eq", true),
    ("ends_with", "eq", true), ("dedup", "eq", true), ("cmp", "cmp", true), ("partial_cmp", "partial_cmp", true), ("lt", "partial_cmp", true), ("le", "partial_cmp", true), ("gt", "partial_cmp", true),
    ("ge", "partial_cmp", true), ("max", "cmp", true), ("min", "cmp", true), ("sort", "cmp", true),
];

impl Gen {
    pub(super) fn live(&self, ruby: &str, rust: &str) -> bool {
        let outer = self.scopes.iter().take(self.scopes.len() - 1).any(|s| s.names.iter().any(|x| x.ruby == ruby));
        let last = &self.scopes[self.scopes.len() - 1];
        let other = last.names.iter().any(|x| x.ruby == ruby && (x.rust != rust || x.pinned || self.cx.held.borrow().contains(rust)));
        outer || other || self.scopes.iter().any(|s| s.drops.iter().any(|d| d == ruby))
    }

    pub(super) fn declare(&mut self, name: &str, is_mut: bool, at: usize) -> String {
        self.is_bound(at);
        let mut base = ident(name);
        if position(&base).is_some() {
            base = format!("_{}", base); // `_1` belongs to Ruby
        }
        // `me` is self where that has to be a cell, and these are Gen::temp's.
        if base == "me" || base.strip_prefix("tmp_").is_some_and(is_digits) {
            base.push('_');
        }
        if self.same_names {
            let last = self.scopes.len() - 1;
            if let Some(n) = self.scopes[last].names.iter().rev().find(|n| n.rust == name) {
                return n.ruby.clone();
            }
        }
        let mut cand = base.clone();
        let mut n = 2;
        loop {
            // `me` is the cell a method's own `self` lives in, and nothing else.
            let clash = cand == "me" || cand == self.self_name || if self.unique { self.taken.contains(&cand) } else { self.live(&cand, name) || self.taken.contains(&cand) && self.dropped.contains(&cand) != self.drops_it };
            // `let m = { let m = make(); .. };`: should the inner one panic when it is dropped, the outer one is not it.
            let clash = clash || self.drops_it && self.dropping[self.let_from..].contains(&cand);
            if !clash {
                break;
            }
            // (`tmp_2` is what Gen::temp makes, and may be one already.)
            cand = format!("{}{}_{}", base, if base == "tmp" { "_" } else { "" }, n);
            n += 1;
        }
        self.taken.insert(cand.clone());
        if self.drops_it {
            self.dropped.insert(cand.clone());
            if self.destructors {
                self.dropping.push(cand.clone());
            }
        }
        self.stateless.remove(&cand);
        let last = self.scopes.len() - 1;
        self.scopes[last].names.push(Name { rust: name.to_string(), ruby: cand.clone(), is_mut, at, pinned: false });
        cand
    }

    // Declares a pattern's variable, noting whether this scope now owns something droppable.
    pub(super) fn declare_pat(&mut self, p: &Pat, name: &str, is_mut: bool) -> String {
        let t = self.cx.full(&self.cx.types[p.id]);
        // (A `fn(i32) -> D` owns nothing, even if a closure is what stands there.)
        let owns = self.needs_drop(&t) && !(matches!(t, Ty::Fn(_, _)) && self.is_idle_code(p.id));
        // (`if ready() && let Some(x) = make()` drops the x also if it never got that far.)
        self.drops_it = owns && (!self.trying || self.chained && !self.in_matches);
        let ruby = self.declare(name, is_mut, p.id);
        self.drops_it = false;
        if owns {
            self.on_exit(&ruby, &t);
            if !self.unseen.is_empty() {
                let notes = self.moves_at(p.id, None);
                self.takes.extend(notes);
            }
        }
        ruby
    }

    // For the end of a scope with this body. Where `next`, `break` or `return` leave several `ensure`s at once, Ruby
    // runs them all a second time if one of them raises.
    pub(super) fn drops_after(&self, body: &str, names: &Vec<String>) -> Vec<String> {
        let jumps = || body.lines().any(|l| l.trim_start() == "ensure") && body.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| ["next", "break", "return"].contains(&w));
        // And all variables called `_x` are one; and what is made for the pattern of a `while let` is dropped after the loop, too.
        let shared = || self.risky.contains("drop") && names.iter().any(|n| n.starts_with('_') || self.scopes.iter().any(|s| s.drops.contains(n)));
        if !self.destructors || !shared() && !jumps() {
            return self.drop_names(names);
        }
        let mut out = Vec::new();
        for run in names.chunk_by(|a, b| !self.shapes.contains_key(a) && !self.shapes.contains_key(b)) {
            out.push(if run.len() == 1 { self.drop_now(&run[0]) } else { format!("Rust.drop_each({})", emptied(run)) });
        }
        out
    }

    pub(super) fn on_exit(&mut self, ruby: &str, t: &Ty) {
        match self.drop_parts(t) {
            Some(parts) => self.shapes.insert(ruby.to_string(), parts),
            None => self.shapes.remove(ruby),
        };
        let last = self.scopes.len() - 1;
        if self.scopes[last].drops.iter().any(|d| d == ruby) {
            return;
        }
        self.scopes[last].drops.push(ruby.to_string());
    }

    // `at` will hold a pointer to the variable `ruby`, for as long as that is in scope.
    pub fn pin(&mut self, ruby: &str, at: &str) {
        for s in self.scopes.iter_mut().rev() {
            if let Some(n) = s.names.iter_mut().rev().find(|n| n.ruby == ruby) {
                n.pinned = true;
                if !s.places.iter().any(|p| p == at) {
                    s.places.push(at.to_string());
                }
                return;
            }
        }
        // `this` and `me` belong to all of the function.
        if let Some(s) = self.scopes.first_mut().filter(|s| (ruby == "this" || ruby == "me") && !s.places.iter().any(|p| p == at)) {
            s.places.push(at.to_string());
        }
    }

    // Something looks at the variable `ruby` through a closure, and still should when the program has
    // another of the same name.
    pub(super) fn keep_name(&mut self, ruby: &str) {
        for s in self.scopes.iter_mut().rev() {
            if let Some(n) = s.names.iter_mut().rev().find(|n| n.ruby == ruby) {
                n.pinned = true;
                return;
            }
        }
    }

    // Which pattern made this variable, and is it a `mut` one?
    pub fn declared(&self, name: &str) -> Option<(usize, bool)> {
        self.named(name).map(|n| (n.at, n.is_mut))
    }

    // The variable that this path is. (`uri::HTTP` is none, even if there is one called `uri`.)
    pub fn variable(&self, p: &Path) -> Option<String> {
        if p.segs.len() == 1 { self.name_of(&p.segs[0]) } else { None }
    }

    pub fn name_of(&self, name: &str) -> Option<String> {
        self.named(name).map(|n| n.ruby.clone())
    }

    pub(super) fn named(&self, name: &str) -> Option<&Name> {
        for s in self.scopes.iter().rev() {
            if s.names.is_empty() {
                continue; // most of them
            }
            for n in s.names.iter().rev() {
                if n.rust == name {
                    return Some(n);
                }
            }
        }
        if !name.contains('#') {
            return None;
        }
        for (name, limit) in self.cx.meanings(name) {
            for s in self.scopes.iter().rev() {
                if let Some(n) = s.names.iter().rev().find(|n| n.rust == name && n.at < limit) {
                    return Some(n);
                }
            }
        }
        None
    }

    // A name that no variable has.
    pub(super) fn free_like(&mut self, base: &str) -> String {
        let mut name = base.to_string();
        while !self.taken.insert(name.clone()) {
            name.push('_');
        }
        name
    }

    pub fn temp(&mut self) -> String {
        self.temp_count += 1;
        format!("tmp_{}", self.temp_count)
    }

    // Leaves the innermost scope, dropping what it owns even on early exits and panics.
    pub(super) fn close_scope(&mut self, body: String, in_method: bool) -> String {
        let mut body = body;
        let mut drops = if self.cuts.is_empty() { Vec::new() } else { self.cuts_here() };
        if !self.unseen.is_empty() {
            drops.extend(self.leaks_here(&mut body));
        }
        let mut scope = self.scopes.pop().unwrap();
        if !scope.places.is_empty() {
            scope.places.dedup();
            body = format!("{} = nil\n{}", scope.places.join(" = "), body);
        }
        if scope.drops.is_empty() && drops.is_empty() {
            return body;
        }
        drops.extend(self.drops_after(&body, &scope.drops.iter().rev().cloned().collect()));
        if in_method {
            return format!("ensure!{}\nensure\n{}", indent(&body), indent(&drops.join("\n")));
        }
        format!("begin\n{}\nensure\n{}\nend", indent(&body), indent(&drops.join("\n")))
    }

    pub(super) fn listen(&mut self, e: &Expr) {
        self.quiet = self.is_quiet(e);
    }

    // Is there a RefCell in it that whoever prints or compares it has to borrow? Whoever clones it stops at an Rc.
    fn holds_refcell(&self, t: &Ty, deep: bool) -> bool {
        let on = |x: &Ty| !matches!(x, Ty::Con(n, _) if n == "Weak" || !deep && n == "Rc") && (deep || !matches!(x, Ty::Ref(_)));
        self.inside(if deep { "refcell" } else { "own refcell" }, t, &on, &|x| is_con(&strip(x), "RefCell"))
    }

    // True if no two RefCell borrows can overlap while this expression runs.
    pub(super) fn is_quiet(&self, e: &Expr) -> bool {
        if self.quiet_ids.0 <= e.id && e.id < self.quiet_ids.1 {
            return true;
        }
        // Only what borrows here will ever ask.
        let mut borrows = false;
        walk(e, &mut |x| {
            if let ExprKind::Method(_, m, _, _) = &x.kind {
                borrows = borrows || m == "borrow" || m == "borrow_mut";
            }
        });
        if !borrows {
            return true;
        }
        // The program's own operators and destructors, and what std does for `{:?}`, `==` and `clone`, borrow without a word.
        let mut shared = 0;
        let mut unique = 0;
        let mut loud = self.loud.contains("drop") || self.loud.contains("deref");
        let looks = |x: &Expr| self.holds_refcell(&strip(&self.own_ty(x)), true);
        let own = |x: &Expr, by: &str| self.loud.contains(by) && self.inside("own", &self.own_ty(x), &|_| true, &|t| self.cx.is_user(&con_name(&strip(t))));
        walk(e, &mut |x| match &x.kind {
            ExprKind::Format(pieces) => {
                for a in pieces.iter().filter_map(|p| p.arg.as_ref()) {
                    shared += looks(a) as usize;
                    loud = loud || own(a, "fmt");
                }
            }
            ExprKind::Macro(name, args) if name.contains("assert_") && args.len() > 1 => {
                shared += looks(&args[0]) as usize;
                loud = loud || own(&args[0], "eq") || own(&args[0], "fmt");
            }
            ExprKind::Binary(op, a, _) if ["==", "!=", "<", ">", "<=", ">="].contains(&op.as_str()) => {
                shared += looks(a) as usize;
                loud = loud || operators(op).iter().any(|f| own(a, f));
            }
            ExprKind::Binary(op, _, _) => loud = loud || operators(op).iter().any(|f| self.loud.contains(*f)),
            ExprKind::Assign(op, _, _) if op != "=" => loud = loud || operators(op).iter().any(|f| self.loud.contains(*f)),
            ExprKind::Unary(op, _) => loud = loud || op == "-" && self.loud.contains("neg") || op == "!" && self.loud.contains("not"),
            ExprKind::Index(_, _) => loud = loud || self.loud.contains("index") || self.loud.contains("index_mut"),
            ExprKind::For(_, _, _, _) => loud = loud || self.loud.contains("next") || self.loud.contains("into_iter"),
            // `Ref::clone(&x.borrow())` is about the guard itself.
            ExprKind::Path(p) if p.segs.len() > 1 && ["Ref", "RefMut"].contains(&p.segs[p.segs.len() - 2].as_str()) => loud = true,
            ExprKind::Method(recv, m, _, _) => {
                let found = self.cx.res.get(&x.id);
                let user = found.is_none_or(|r| self.cx.sigs[r.callee.sig].user);
                if user {
                    // (Or a method of the guard itself.)
                    loud = loud || self.loud.contains(m) || found.is_some_and(|r| is_guard(&con_name(unborrowed(&r.callee.self_ty))));
                } else if m == "borrow_mut" || m == "try_borrow_mut" {
                    unique += 1;
                } else if m == "borrow" || m == "try_borrow" {
                    shared += 1;
                } else if ["replace", "replace_with", "take", "swap"].contains(&m.as_str()) && self.cx.res.get(&x.id).is_some_and(|r| self.cx.sigs[r.callee.sig].owner == "RefCell") {
                    unique += 1;
                } else if let Some((_, f, deep)) = LOOKERS.iter().find(|(n, _, _)| n == m) {
                    let t = strip(&self.own_ty(recv));
                    shared += self.holds_refcell(&t, *deep) as usize;
                    loud = loud || own(recv, f);
                }
            }
            ExprKind::Call(f, _) => match self.cx.calls.get(&f.id) {
                Some(c) => {
                    let s = &self.cx.sigs[c.sig];
                    loud = loud || (s.user && self.loud.contains(&s.name));
                }
                None => {
                    let ctor = match &f.kind {
                        ExprKind::Path(p) => p.canon[p.canon.len() - 1].chars().next().unwrap().is_uppercase() || p.canon.len() > 1,
                        _ => false,
                    };
                    loud = loud || !ctor;
                }
            },
            ExprKind::Await(_) => loud = true,
            _ => {}
        });
        !loud && (unique == 0 || unique + shared == 1)
    }

    pub(super) fn drop_temps(&mut self, mark: usize) -> Vec<String> {
        let mut out = Vec::new();
        while self.temps.len() > mark {
            let t = self.temps.pop().unwrap();
            out.extend(self.drop_temp(&t));
        }
        out
    }

    pub(super) fn drop_temp(&mut self, name: &String) -> Vec<String> {
        let mut out = self.temp_cuts(name);
        out.push(self.drop_now(name));
        out
    }

    fn temp_cuts(&mut self, name: &String) -> Vec<String> {
        let mut out = Vec::new();
        let cuts = std::mem::take(&mut self.cuts);
        for c in cuts.iter().filter(|c| c.ends && self.cut_temps.get(&c.root) == Some(name)).collect::<Vec<_>>() {
            out.push(self.cut_text(name, c));
        }
        self.cuts = cuts;
        out
    }

    // A block in the middle of an expression. Before 2024 the temporaries of its last line were those of
    // the whole statement around it.
    pub(super) fn open_block(&mut self, b: &Block) -> String {
        self.open_tail = true;
        self.block_body(b)
    }

    pub(super) fn block_body(&mut self, b: &Block) -> String {
        let open = std::mem::take(&mut self.open_tail);
        let known = self.mark();
        self.scopes.push(Scope::default());
        let outer_quiet = self.quiet;
        let mut lines: Vec<String> = std::mem::take(&mut self.prologue);
        lines.extend(std::mem::take(&mut self.takes));
        for s in &b.stmts {
            let mark = self.temps.len();
            match s {
                Stmt::Let(pat, ty, init, els) => {
                    if let (Some(x), true) = (init, self.binds_mut(pat)) {
                        self.mark_written(x);
                    }
                    if let (None, Some(e)) = (ty, init) {
                        self.note_items(e);
                    }
                    let told = self.told_of(pat, init);
                    let depth = self.scopes.len() - 1;
                    let owned = self.scopes[depth].drops.len();
                    lines.push(self.let_stmt(pat, init, els));
                    if self.destructors && self.temps.len() > mark {
                        // If dropping one of its temporaries panics, the others go before what the `let` has made.
                        let (made, kept): (Vec<String>, Vec<String>) = self.scopes[depth].drops.split_off(owned).into_iter().partition(|d| self.temps[mark..].contains(d) || self.operands.contains(d));
                        self.scopes[depth].drops.extend(kept);
                        self.scopes[depth].drops.extend(made);
                    }
                    self.learn_let(pat, told)
                }
                Stmt::Expr(e) => {
                    lines.push(self.stmt(e));
                    self.learn_from(e, b);
                }
            }
            lines.extend(std::mem::take(&mut self.prologue));
            lines.extend(std::mem::take(&mut self.takes));
            let done = self.drop_temps(mark);
            let leaves = match s {
                Stmt::Expr(e) => self.cx.expr_diverges(e),
                _ => false,
            };
            if !leaves {
                lines.extend(done);
            }
        }
        // Written out, `println!` is a block with a statement in it: its temporaries end there.
        let prints = |e: &Expr| matches!(&e.kind, ExprKind::Macro(name, _) if ["println", "print", "eprintln", "eprint"].contains(&name.as_str()));
        if let Some(e) = b.tail.as_ref().filter(|e| prints(e)) {
            let mark = self.temps.len();
            lines.push(self.stmt(e));
            lines.extend(std::mem::take(&mut self.prologue));
            lines.extend(std::mem::take(&mut self.takes));
            lines.extend(self.drop_temps(mark));
        } else if let Some(e) = &b.tail {
            let mark = self.temps.len();
            let depth = self.scopes.len() - 1;
            let owned = self.scopes[depth].drops.len();
            self.listen(e);
            self.standing = e.id;
            let old = !self.cx.new_tails.contains(&e.id) && self.closure_body != e.id;
            if !old {
                self.ends_here(e);
            }
            lines.push(match &e.kind {
                ExprKind::Block(b) if old => self.open_block(b),
                ExprKind::Block(b) => self.block_body(b),
                _ => self.val(e),
            });
            // Temporaries in a tail expression used to outlive the block's own variables. (Not operands that wait for
            // the others: these are gone first if one of those panics. Nor what one side of `||` needed, which is gone with that.)
            let (waiting, late): (Vec<String>, Vec<String>) = if old {
                self.scopes[depth].drops.split_off(owned).into_iter().partition(|d| self.operands.contains(d) || !self.temps.contains(d))
            } else {
                Default::default()
            };
            if open && old {
                self.scopes[depth - 1].drops.extend(late);
                self.scopes[depth].drops.extend(waiting);
            } else if old {
                self.temps.truncate(mark);
                for (i, t) in late.into_iter().enumerate() {
                    self.scopes[depth].drops.insert(i, t);
                }
                self.scopes[depth].drops.extend(waiting);
            } else {
                self.temps.truncate(mark);
            }
        }
        self.quiet = outer_quiet;
        self.back_to(known);
        lines.retain(|l| !l.is_empty());
        if let (Some(Stmt::Let(_, _, _, _)), None, true) = (b.stmts.last(), &b.tail, lines.last().is_some_and(|l| l.contains(" => "))) {
            lines.push("nil".to_string()); // `(a => b)` has no value in Ruby, not even nil
        }
        let text = self.close_scope(lines.join("\n"), false);
        text
    }

    // An expression standing where a block could: an arm, a closure body, an else branch.
    pub(super) fn body_of(&mut self, e: &Expr) -> String {
        if let ExprKind::Block(b) = &e.kind {
            return self.block_body(b);
        }
        let tail = match &e.kind {
            ExprKind::Tuple(items) if items.is_empty() => None,
            _ => Some(Box::new(e.clone())),
        };
        let stmts = Vec::new();
        self.block_body(&Block { stmts, tail })
    }

    pub(super) fn let_stmt(&mut self, pat: &Pat, init: &Option<Expr>, els: &Option<Block>) -> String {
        let outer = std::mem::replace(&mut self.let_from, self.dropping.len());
        let text = self.let_text(pat, init, els);
        self.let_from = outer;
        if let (PatKind::Bind(name, _, _, None), Some(e)) = (&pat.kind, init) {
            if let (true, Some(n)) = (is_con(&self.ty(e), "Iter"), self.name_of(name)) {
                self.iters.insert(n, e.clone());
            }
        }
        text
    }

    // The temporaries in `let x = &make();` or `let x = Holder { it: &make() };` that live as long as x would.
    pub(super) fn extend_temps(&mut self, e: &Expr) {
        self.extend_to(e, self.scopes.len() - 1);
    }

    fn extend_to(&mut self, e: &Expr, depth: usize) {
        match &e.kind {
            ExprKind::Ref(_, x) => {
                self.extend_place(x, depth);
                self.extend_to(x, depth);
            }
            ExprKind::Unary(op, x) if op.starts_with("&raw") => {
                self.extend_place(x, depth);
                self.extend_to(x, depth);
            }
            ExprKind::Cast(x, _) => self.extend_to(x, depth),
            ExprKind::Tuple(items) | ExprKind::Array(items, _) => items.iter().for_each(|x| self.extend_to(x, depth)),
            ExprKind::Struct(_, fields, _) => fields.iter().for_each(|f| self.extend_to(&f.value, depth)),
            ExprKind::Call(f, args) if matches!(&f.kind, ExprKind::Path(p) if self.cx.calls.get(&f.id).is_none() && self.cx.ctor(&p.canon).is_some()) => args.iter().for_each(|x| self.extend_to(x, depth)),
            ExprKind::Block(Block { tail: Some(x), .. }) if self.const_blocks.contains(&e.id) => self.extend_to(x, FOREVER),
            ExprKind::Block(Block { tail: Some(x), .. }) | ExprKind::Labeled(_, Block { tail: Some(x), .. }) => self.extend_to(x, depth),
            ExprKind::If(_, a, Some(b)) => {
                if let Some(x) = &a.tail {
                    self.extend_to(x, depth);
                }
                self.extend_to(b, depth);
            }
            ExprKind::Match(_, arms) => arms.iter().for_each(|a| self.extend_to(&a.body, depth)),
            ExprKind::Macro(name, args) if name == "format_args" => {
                let ExprKind::Format(pieces) = &args[0].kind else { return };
                for x in pieces.iter().filter_map(|p| p.arg.as_ref()) {
                    self.extend_place(x, depth);
                    self.extend_to(x, depth);
                }
            }
            _ => {}
        }
    }

    // `&make().field[0]` keeps all that make() gave.
    fn extend_place(&mut self, e: &Expr, depth: usize) {
        match &e.kind {
            ExprKind::Field(x, _) | ExprKind::Index(x, _) | ExprKind::Ref(_, x) => self.extend_place(x, depth),
            ExprKind::Unary(op, x) if op == "*" || op.starts_with("&raw") => self.extend_place(x, depth),
            _ => {
                self.extended.insert(e.id, depth);
            }
        }
    }

    // Gets to a place, but does not look at what is there.
    pub(super) fn go_to(&mut self, e: &Expr) -> String {
        let e = self.inner_place(e);
        match &e.kind {
            ExprKind::Path(_) => String::new(),
            // What a field was taken of goes at the end of the statement if nobody else has it.
            ExprKind::Field(x, _) if !self.runs_deref(e) && (self.is_place(x) || !self.any_drop) => self.go_to(x),
            ExprKind::Unary(op, x) if op == "*" && (matches!(self.own_ty(x), Ty::Ref(_) | Ty::RefMut(_)) || is_con(&self.own_ty(x), "*ptr")) => if self.is_place(x) { self.go_to(x) } else { self.expr(x) },
            _ => self.expr(e),
        }
    }

    pub(super) fn let_text(&mut self, pat: &Pat, init: &Option<Expr>, els: &Option<Block>) -> String {
        let e = match init {
            Some(e) => e,
            None => {
                // `let (a, b);`: they get their values later, one by one.
                let mut names = Vec::new();
                walk_binds(pat, &mut |p, name| names.push(self.declare_pat(p, name, true)));
                return if names.is_empty() { String::new() } else { format!("{} = nil", names.join(" = ")) };
            }
        };
        self.listen(e);
        if self.any_drop {
            if binds_by_ref(pat) {
                self.extend_place(e, self.scopes.len() - 1);
            }
            self.extend_temps(e);
        }
        let names = || pat.has(&|p| matches!(p.kind, PatKind::Bind(_, _, _, _)));
        if (els.is_none() && !names() || matches!(pat.kind, PatKind::Wild)) && self.is_place(e) {
            return self.go_to(e); // `let _ = x` does not move, and `let Pair { .. } = x` does not even look
        }
        if let PatKind::Wild = &pat.kind {
            // `let _ = f()` drops at once.
            let t = self.own_ty(e);
            let mut e = e;
            while let (ExprKind::Repeat(x, _, false), false) = (&e.kind, self.needs_drop(&t)) {
                if self.const_blocks.contains(&x.id) {
                    break; // not even that for `[const { .. }; 0]`
                }
                e = x; // it may be larger than the memory, as long as nobody looks
            }
            if self.is_place(e) {
                return self.go_to(e);
            }
            let v = self.kept_val(e);
            return if self.needs_drop(&t) { self.drop_value(&v, &t) } else { v };
        }
        if let Some(b) = els {
            let depth = self.scopes.len() - 1;
            let owned = self.scopes[depth].drops.len();
            let by_cell = spread(pat).iter().any(|p| self.binds_cell(p));
            let (v, cell) = if by_cell { self.subject_cell(e) } else { (self.subject(e, pat), String::new()) };
            let keep = self.keep_whole;
            // Everything made for this is gone before the `else`.
            let made: Vec<String> = self.scopes[depth].drops[owned..].iter().rev().cloned().collect();
            let mut held = Vec::new();
            held.append(&mut self.takes);
            let mut other: Vec<String> = made.iter().flat_map(|n| self.temp_cuts(n)).collect();
            other.extend(self.drop_names(&made));
            other.push(self.block_body(b));
            let bound = self.scopes[depth].drops.len();
            self.keep_whole = keep;
            // The names are the block's, whose end drops them also if it never gets this far.
            let chained = std::mem::replace(&mut self.chained, true);
            let test = if by_cell { self.test_cell(&v, pat, &cell) } else { self.test_item(e, &v, pat) };
            self.chained = chained;
            self.takes_whole(e, &v, pat);
            if test.contains(", ") && self.scopes[depth].drops.len() > bound {
                // What the first half of the pattern has bound is not ours if the second did not fit.
                other.insert(0, format!("{} = nil", self.scopes[depth].drops[bound..].join(" = ")));
            }
            let test = self.opened(test, pat);
            return format!("unless {}\n{}\nend", test, indent(&other.join("\n")));
        }
        self.eats = false;
        self.holds = false;
        if let PatKind::Bind(name, m, RefKind::Move, None) = &pat.kind {
            let v = self.kept_val(e);
            self.owners.insert(pat.id);
            // A closure that takes nothing along has nothing to drop.
            let still = !self.holds && !*m && matches!(&e.kind, ExprKind::Closure(_, _, _)) && v.starts_with("->");
            let ruby = if still { self.declare(name, false, pat.id) } else { self.declare_pat(pat, name, *m) };
            if self.eats && matches!(&e.kind, ExprKind::Closure(_, _, _)) { self.single_use.insert(ruby.clone()) } else { self.single_use.remove(&ruby) };
            // (Giving one of these on uses nothing up.)
            if self.any_drop && matches!(&e.kind, ExprKind::Closure(_, _, _)) && self.cx.captured(e).iter().all(|h| h.by == Use::Shared || h.by == Use::Value && h.copy) {
                self.copied_code.insert(ruby.clone());
            } else {
                self.copied_code.remove(&ruby);
            }
            if !self.holds && !*m && matches!(&e.kind, ExprKind::Closure(_, _, _)) {
                self.stateless.insert(ruby.clone());
            }
            return format!("{} = {}", ruby, v);
        }
        if let PatKind::Bind(name, _, by, None) = &pat.kind {
            // (Not counting what only lives as long as this statement.)
            let waiting = |g: &Gen| g.scopes.iter().map(|s| s.drops.iter().filter(|d| !g.temps.contains(d) && !g.operands.contains(*d)).count()).sum::<usize>();
            let before = waiting(self);
            let v = if *by == RefKind::Mut { self.mutref(e) } else if self.is_place(e) { self.expr(e) } else { self.val(e) };
            let kept = waiting(self) > before; // `let ref mut x = make();` has a variable for what was made
            let t = self.own_ty(e);
            self.drops_it = !kept && !self.is_place(e) && self.needs_drop(&t);
            let ruby = self.declare(name, false, pat.id);
            if std::mem::take(&mut self.drops_it) {
                self.on_exit(&ruby, &t); // `let ref x = make();`
            }
            return format!("{} = {}", ruby, v);
        }
        if let PatKind::Tuple(items) = &pat.kind {
            if items.is_empty() {
                return self.val(e);
            }
            // (What is copied is still there for others, too.)
            let kept = items.iter().any(|i| {
                let t = self.cx.full(&self.cx.types[i.id]);
                self.any_drop && (binds_by_ref(i) || !matches!(i.kind, PatKind::Wild) && self.cx.is_copy(&t)) || matches!(i.kind, PatKind::Wild) && self.needs_drop(&t)
            }) && { let t = self.own_ty(e); self.needs_drop(&t) };
            if self.all_simple(items) && (kept || self.any_drop && binds_by_ref(pat)) && self.is_place(e) {
                // Only the parts with a name move; the rest stays where it is, and so does what is a `ref`.
                let from = self.expr(e);
                let mut moves = Vec::new();
                for (at, i) in items.iter().enumerate() {
                    if !matches!(i.kind, PatKind::Wild) {
                        let t = self.cx.full(&self.cx.types[i.id]);
                        let part = format!("{}[{}]", atom(&from), at);
                        let part = if binds_by_ref(i) { part } else if self.needs_drop(&t) { format!("{}.move_out({})", atom(&from), at) } else if self.is_copy_object(&t) { self.copied(&part, &t) } else { part };
                        moves.push(format!("{} = {}", self.pat(i), part));
                    }
                }
                return moves.join("\n");
            }
            // With a `ref` in there, the whole tuple stays.
            let whole = self.any_drop && binds_by_ref(pat) && !self.is_place(e) && { let t = self.own_ty(e); self.needs_drop(&t) };
            if self.all_simple(items) && !whole {
                let v = self.kept_val(e);
                let mut names = Vec::new();
                let mut rest = String::new();
                for i in items {
                    let t = self.cx.full(&self.cx.types[i.id]);
                    if matches!(i.kind, PatKind::Wild) && !self.is_place(e) && self.needs_drop(&t) {
                        // Nobody wants this part of a value that is gone after this line.
                        names.push(self.temp());
                        rest.push_str(&format!("\n{}", self.drop_value(&names[names.len() - 1], &t)));
                        continue;
                    }
                    self.fresh = self.is_made(e);
                    names.push(self.pat(i));
                    self.fresh = false;
                }
                if let ExprKind::Tuple(parts) = &e.kind {
                    if parts.len() > 1 {
                        return format!("{} = {}{}", names.join(", "), &v[6..v.len() - 1], rest);
                    }
                }
                if names.len() == 1 {
                    return format!("{} = {}[0]{}", names[0], atom(&v), rest);
                }
                return format!("{} = {}{}", names.join(", "), v, rest);
            }
        }
        if spread(pat).iter().any(|p| self.binds_cell(p)) {
            let (v, cell) = self.subject_cell(e);
            return self.test_cell(&v, pat, &cell); // `let x @ _ = &mut n;`
        }
        let v = if matches!(pat.kind, PatKind::Bind(_, _, RefKind::Move, Some(_))) && !self.is_place(e) {
            self.keep_whole = true; // `let whole @ (_, n) = make();`
            self.val(e)
        } else {
            self.subject(e, pat)
        };
        if spread(pat).len() > 1 {
            return self.test_pat(&v, pat);
        }
        let mut from = None;
        if let (PatKind::Bind(_, _, RefKind::Move, Some(_)), true, false) = (&pat.kind, self.is_place(e), self.keep_whole) {
            // `let whole @ (_, n) = x;`
            from = Some(if let ExprKind::Path(_) = &e.kind { format!("{} = nil", self.expr(e)) } else { self.move_out(e) });
        }
        self.fresh = self.is_made(e);
        let p = self.pat(pat);
        self.fresh = false;
        self.takes.extend(from);
        format!("{} => {}", atom(&v), p)
    }

    pub(super) fn all_simple(&self, items: &Vec<Pat>) -> bool {
        items.iter().all(|p| match &p.kind {
            PatKind::Bind(_, _, _, None) => !self.needs_ref(p),
            PatKind::Wild => true,
            _ => false,
        })
    }

    pub(super) fn stmt(&mut self, e: &Expr) -> String {
        match &e.kind {
            // `{ x };` moves x, and there it ends.
            ExprKind::Block(b) if self.is_hollow(e) || !self.needs_drop(&self.own_ty(e)) => return self.block_body(b),
            ExprKind::Method(recv, name, _, args) if name == "insert" && args.len() == 2 => {
                let res = self.cx.res[&e.id].clone();
                let owner = con_name(&res.recv);
                let t = self.cx.full(&res.recv);
                if (owner == "HashMap" && !self.asks_capacity || owner == "BTreeMap") && !self.needs_drop(&t) {
                    self.listen(e);
                    let r = self.receiver(recv, &res, SelfKind::Mut);
                    let k = self.val(&args[0]);
                    return format!("{}[{}] = {}", atom(&r), k, self.val(&args[1]));
                }
            }
            _ => {}
        }
        self.listen(e);
        let t = self.own_ty(e);
        let place = self.is_place(e) && !self.needs_drop(&t); // `x;` moves x, too
        self.standing = e.id;
        let s = if place { self.expr(e) } else { self.val_or_junk(e) };
        let flows = match &e.kind {
            ExprKind::If(_, _, None) | ExprKind::While(_, _, _) | ExprKind::For(_, _, _, _) => true,
            _ => self.cx.expr_diverges(e),
        };
        if !place && !flows && self.needs_drop(&t) {
            return self.drop_value(&s, &t);
        }
        s
    }
}
