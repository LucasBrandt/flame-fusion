// Closures: what they capture, and how.
use super::*;

// `call` gets the closure as `&f`, and nothing is left of what it owns afterwards.
pub(super) fn using(closure: &str, call: &str) -> String {
    let at = call.rfind("&f").unwrap();
    let f = free_name("f", &format!("{} {}", &call[..at], &call[at + 2..]));
    format!("Rust.using({}) {{ |{}| {}&{}{} }}", closure, f, &call[..at], f, &call[at + 2..])
}

// A path to a field, as `part` wants it.
pub(super) fn path_text(mut path: Vec<String>) -> String {
    if path.len() == 1 { path.remove(0) } else { format!("[{}]", path.join(", ")) }
}

impl Gen {
    // A closure is not its function: it says where it is itself.
    pub(super) fn closure_parts(&mut self, e: &Expr, params: &Vec<ParamDef>, body: &Expr) -> (Vec<String>, String) {
        let tracked = std::mem::replace(&mut self.tracked, false);
        let outside = std::mem::replace(&mut self.outside, self.scopes.len());
        let out = self.closure_text(e, params, body);
        self.outside = outside;
        self.tracked = tracked;
        out
    }

    pub(super) fn closure_text(&mut self, e: &Expr, params: &Vec<ParamDef>, body: &Expr) -> (Vec<String>, String) {
        let ret = match strip(&self.own_ty(e)) {
            Ty::Fn(_, r) => *r,
            _ => unit(),
        };
        self.rets.push(ret);
        self.scopes.push(Scope::default());
        let loops = std::mem::take(&mut self.loops);
        let temps = std::mem::take(&mut self.temps);
        let mut lines = Vec::new();
        let mut names = Vec::new();
        for p in params {
            names.push(self.param(&p.pat, &mut lines));
        }
        lines.push(self.body_of(body));
        if self.leaves_owned(body) {
            lines.push("nil".to_string());
        }
        self.temps = temps;
        self.loops = loops;
        self.rets.pop();
        lines.retain(|l| !l.is_empty());
        let text = self.close_scope(lines.join("\n"), false);
        (names, text)
    }

    // `|| { let guard = f(); }` returns (), but Ruby would hand out the guard, to be dropped once more.
    pub(super) fn leaves_owned(&mut self, body: &Expr) -> bool {
        let last = match &body.kind {
            ExprKind::Block(b) if b.tail.is_none() => b.stmts.last(),
            _ => None,
        };
        match last {
            Some(Stmt::Let(_, _, Some(x), _)) => {
                let t = self.own_ty(x);
                self.any_drop && self.needs_drop(&t)
            }
            _ => false,
        }
    }

    pub(super) fn lambda(&mut self, e: &Expr, params: &Vec<ParamDef>, body: &Expr, is_move: bool) -> String {
        let mark = self.used.len();
        let depth = self.scopes.len();
        let saved = self.saw_return;
        let (ps, text) = self.closure_parts(e, params, body);
        self.saw_return = saved;
        let list = if ps.is_empty() { "->".to_string() } else { format!("->({})", ps.join(", ")) };
        let code = format!("{} {}", list, braces("", &text));
        self.note_captures(e, body);
        self.own_captures(code, mark, depth, is_move)
    }

    pub(super) fn note_captures(&mut self, e: &Expr, body: &Expr) {
        self.whole = self.taken_whole(body);
        self.captured = self.taken_parts(body);
        if self.cx.edition(e.id) < 2021 {
            self.whole = self.used.clone();
            self.captured.clear();
        }
        self.caught = self.captures(body);
        // What an async closure takes along goes on to its future, which outlives the call.
        let hands_on = matches!(&body.kind, ExprKind::Async(_, Takes::Params));
        self.lends = hands_on;
        self.moved = if hands_on { Vec::new() } else { self.moved_in(body) };
    }

    // The outer variables that are gone, or a part of them is, once this has run. A closure takes those
    // along even without `move`.
    pub(super) fn moved_in(&self, body: &Expr) -> Vec<String> {
        let mut looked_at: HashSet<usize> = HashSet::new();
        looked_at.extend(crate::ast::patterns_of(body).iter().filter(|(_, pats)| !pats.iter().any(|p| self.takes_some(p))).map(|(id, _)| *id));
        let mut out = Vec::new();
        walk(body, &mut |e| {
            match &e.kind {
                ExprKind::Ref(_, x) | ExprKind::Unary(_, x) | ExprKind::Field(x, _) | ExprKind::Index(x, _) | ExprKind::Assign(_, x, _) => {
                    looked_at.insert(x.id);
                }
                ExprKind::Method(x, _, _, _) if self.cx.res.get(&e.id).is_none_or(|r| r.chain.len() > 1 || self.cx.sigs[r.callee.sig].self_kind != SelfKind::Value) => {
                    looked_at.insert(x.id);
                }
                // These only look, though nobody wrote a `&`.
                ExprKind::Binary(_, x, y) if is_comparison(e) => looked_at.extend([x.id, y.id]),
                ExprKind::Format(pieces) => looked_at.extend(pieces.iter().flat_map(|p| p.arg.iter().chain(&p.spec_args)).map(|x| x.id)),
                ExprKind::Macro(name, args) if name != "vec" && name != "dbg" => looked_at.extend(args.iter().map(|x| x.id)),
                ExprKind::Path(_) | ExprKind::Field(_, _) => {}
                _ => return,
            }
            let mut x = e;
            while let ExprKind::Field(inner, _) = &x.kind {
                x = inner;
            }
            if let ExprKind::Path(p) = &x.kind {
                let t = self.own_ty(e);
                if !looked_at.contains(&e.id) && matches!(t, Ty::Con(_, _)) && !self.cx.is_copy(&t) {
                    // `let item = made(&item);` in there is about another variable.
                    let outer = p.segs[0] == "self" || self.cx.meant.get(&x.id).is_none_or(|at| self.scopes.iter().any(|s| s.names.iter().any(|n| n.at == *at)));
                    if outer {
                        out.extend(if p.segs[0] == "self" { Some(self.self_name.clone()) } else { self.name_of(&p.segs[0]) });
                    }
                }
            }
        });
        out
    }

    // Does this pattern take anything out of what it looks at?
    pub(super) fn takes_some(&self, p: &Pat) -> bool {
        match &p.kind {
            PatKind::Bind(_, _, by, sub) => {
                let t = self.cx.full(&self.cx.types[p.id]);
                *by == RefKind::Move && !self.cx.ref_binds.contains_key(&p.id) && matches!(t, Ty::Con(_, _)) && !self.cx.is_copy(&t) || sub.as_ref().is_some_and(|s| self.takes_some(s))
            }
            PatKind::Tuple(items) | PatKind::Slice(items) | PatKind::TupleStruct(_, items) | PatKind::Or(items) => items.iter().any(|i| self.takes_some(i)),
            PatKind::Struct(_, fields) => fields.iter().any(|f| self.takes_some(&f.pat)),
            _ => false,
        }
    }

    // What a pattern has a closure take of a place of type `t`: the paths, and if a copy will do. `_` takes
    // nothing. What needs to know the variant of an enum takes all of it, unless there is only one.
    pub(super) fn pattern_parts(&self, p: &Pat, t: &Ty, path: &Vec<String>, out: &mut Vec<(Vec<String>, bool)>) {
        let first = out.len();
        let all = (path.clone(), self.cx.is_copy(t));
        let Ty::Con(name, args) = t else {
            if !matches!(p.kind, PatKind::Wild) {
                out.push(all);
            }
            return;
        };
        let fields = |ids: &[String]| -> Option<(Vec<String>, Vec<Ty>)> {
            let (generics, fields) = match (self.cx.structs.get(name), self.cx.enums.get(name)) {
                (Some(s), _) if !s.is_union => (&s.generics, &s.fields),
                (_, Some(e)) if e.variants.len() == 1 && !e.open && ids.len() > 1 => (&e.generics, &e.variants[0].fields),
                _ => return None,
            };
            Some((fields.iter().map(|f| f.name.clone()).collect(), self.cx.fields_of(generics, args, fields)))
        };
        let into = |field: &str| {
            let field = field.trim_start_matches('_');
            let mut path = path.clone();
            path.push(if is_digits(field) { field.to_string() } else { format!(":{}", ident(field)) });
            path
        };
        let in_order = |items: &Vec<Pat>, types: &Vec<Ty>, out: &mut Vec<(Vec<String>, bool)>| {
            let rest = items.iter().position(|i| matches!(i.kind, PatKind::Rest)).unwrap_or(items.len());
            for (i, item) in items.iter().enumerate().filter(|(i, _)| *i != rest) {
                let at = if i < rest { i } else { types.len() - (items.len() - i) };
                self.pattern_parts(item, &types[at], &into(&at.to_string()), out);
            }
        };
        match &p.kind {
            PatKind::Wild | PatKind::Rest => return,
            PatKind::Or(items) => items.iter().for_each(|i| self.pattern_parts(i, t, path, out)),
            PatKind::Tuple(items) if name == "tuple" => in_order(items, args, out),
            PatKind::TupleStruct(ids, items) => match fields(ids) {
                Some((_, types)) => in_order(items, &types, out),
                None => out.push(all.clone()),
            },
            PatKind::Struct(ids, items) => match fields(ids) {
                Some((names, types)) => {
                    for item in items {
                        match names.iter().position(|n| n.trim_start_matches('_') == item.name.trim_start_matches('_')) {
                            Some(at) => self.pattern_parts(&item.pat, &types[at], &into(&item.name), out),
                            None => out.push(all.clone()),
                        }
                    }
                }
                None => out.push(all.clone()),
            },
            _ => out.push(all.clone()),
        }
        if self.cx.has_impl(t, "Drop") && out[first..].iter().any(|(_, copy)| !copy) {
            out.truncate(first);
            out.push(all);
        }
    }

    // The same for `x` in `match x { .. }`, if that is a variable or a field of one.
    pub(super) fn parts_matched(&self, x: &Expr, pats: &Vec<Pat>) -> Vec<(Vec<String>, bool)> {
        let t = self.cx.exact(&self.cx.types[x.id]);
        let mut out = Vec::new();
        pats.iter().for_each(|p| self.pattern_parts(p, &t, &Vec::new(), &mut out));
        out
    }

    // Is this a struct or a tuple itself, and not an Rc, a Box or a reference to one? What leads through one of
    // those takes that along, not what is behind it.
    pub(super) fn has_fields(&self, e: &Expr) -> bool {
        matches!(&self.cx.own(&self.cx.types[e.id]), Ty::Con(n, _) if n == "tuple" || self.cx.structs.contains_key(n))
    }

    // The outer variables a closure uses as a whole, not just for a field it can copy out.
    pub(super) fn taken_whole(&self, body: &Expr) -> Vec<String> {
        let mut parts: HashSet<usize> = HashSet::new();
        let mut out = Vec::new();
        let pats = crate::ast::patterns_of(body);
        walk(body, &mut |e| match &e.kind {
            ExprKind::Path(_) | ExprKind::Field(_, _) if pats.get(&e.id).is_some_and(|p| self.parts_matched(e, p).iter().all(|(path, copy)| *copy && !(path.is_empty() && matches!(e.kind, ExprKind::Path(_))))) => {
                let mut x = e;
                let mut open = true;
                while let ExprKind::Field(inner, _) = &x.kind {
                    open = open && self.has_fields(inner);
                    x = inner;
                }
                if open {
                    parts.insert(x.id);
                }
            }
            ExprKind::Field(_, _) if self.cx.is_copy(&self.own_ty(e)) => {
                let mut x = e;
                let mut open = true;
                while let ExprKind::Field(inner, _) = &x.kind {
                    open = open && self.has_fields(inner);
                    x = inner;
                }
                if open {
                    parts.insert(x.id);
                }
            }
            ExprKind::Path(p) if !parts.contains(&e.id) => out.extend(self.name_of(&p.segs[0])),
            _ => {}
        });
        out
    }

    // Since 2021 a closure captures `pair.0`, not all of pair, if that is all it mentions. (Not from
    // behind a Box, and not out of something with a Drop of its own.) The paths, as Ruby symbols.
    pub(super) fn taken_parts(&self, body: &Expr) -> HashMap<String, String> {
        let named = |n: &String| if n == "self" { Some(self.self_name.clone()) } else { self.name_of(n) };
        let mut inside: HashSet<usize> = HashSet::new();
        let mut out: HashMap<String, Vec<(String, bool)>> = HashMap::new();
        let mut whole: HashSet<String> = HashSet::new();
        let pats = crate::ast::patterns_of(body);
        walk(body, &mut |e| match &e.kind {
            ExprKind::Path(p) if !inside.contains(&e.id) && pats.contains_key(&e.id) => {
                if let Some(n) = named(&p.segs[0]) {
                    let parts = self.parts_matched(e, &pats[&e.id]);
                    if parts.iter().any(|(path, _)| path.is_empty()) {
                        whole.insert(n);
                    } else {
                        let to = out.entry(n).or_insert_with(Vec::new);
                        to.extend(parts.into_iter().map(|(path, copy)| (path_text(path), copy)));
                    }
                }
            }
            ExprKind::Field(_, _) if !inside.contains(&e.id) => {
                let mut copy = self.cx.is_copy(&self.own_ty(e));
                let mut cut = false;
                let mut path = Vec::new();
                let mut x = e;
                while let ExprKind::Field(inner, name) = &x.kind {
                    let t = self.cx.own(&self.cx.types[inner.id]);
                    let shut = !self.has_fields(inner) || self.cx.has_impl(&t, "Drop") && !copy;
                    if shut {
                        path.clear();
                        copy = matches!(t, Ty::Ref(_)) || self.cx.is_copy(&t);
                        cut = true;
                    } else {
                        path.push(if name.starts_with(|c: char| c.is_ascii_digit()) || is_digits(name.trim_start_matches('_')) { name.trim_start_matches('_').to_string() } else { format!(":{}", ident(name)) });
                    }
                    inside.insert(inner.id);
                    x = inner;
                }
                if let ExprKind::Path(p) = &x.kind {
                    if let Some(n) = named(&p.segs[0]) {
                        path.reverse();
                        if path.is_empty() {
                            whole.insert(n);
                        } else {
                            let parts = pats.get(&e.id).filter(|_| !cut).map(|p| self.parts_matched(e, p)).unwrap_or(vec![(Vec::new(), copy)]);
                            let to = out.entry(n).or_insert_with(Vec::new);
                            to.extend(parts.into_iter().map(|(more, copy)| (path_text([path.clone(), more].concat()), copy)));
                        }
                    }
                }
            }
            ExprKind::Path(p) if !inside.contains(&e.id) => whole.extend(named(&p.segs[0])),
            _ => {}
        });
        let mut texts = HashMap::new();
        for (n, paths) in out.iter().filter(|(n, _)| !whole.contains(*n)) {
            let mut moved: Vec<String> = Vec::new();
            let mut copied: Vec<String> = Vec::new();
            for (p, copy) in paths {
                if paths.iter().any(|(q, _)| p.starts_with(&format!("[{}, ", q.trim_start_matches('[').trim_end_matches(']')))) {
                    continue; // all of what it is in goes along anyway
                }
                let list = if *copy { &mut copied } else { &mut moved };
                if !list.contains(p) {
                    list.push(p.clone());
                }
            }
            if !copied.is_empty() {
                moved.push(format!("copy: [{}]", copied.join(", ")));
            }
            texts.insert(n.clone(), moved.join(", "));
        }
        texts
    }

    // Is there a closure or an iterator inside, which may have some state of its own?
    pub(super) fn holds_code(&mut self, t: &Ty) -> bool {
        let key = show(t);
        if let Some(known) = self.code_memo.get(&key) {
            return *known;
        }
        let answer = self.code_in(t, &mut Vec::new());
        self.code_memo.insert(key, answer);
        answer
    }

    pub(super) fn code_in(&self, t: &Ty, seen: &mut Vec<String>) -> bool {
        match t {
            Ty::Fn(_, _) => true,
            Ty::Con(n, _) if n == "Iter" || n == "closure" => true,
            Ty::Con(n, _) if self.cx.is_user(n) => {
                let key = show(t);
                if seen.contains(&key) {
                    return false;
                }
                seen.push(key);
                self.cx.field_types(t).iter().any(|f| self.code_in(f, seen))
            }
            Ty::Con(_, args) => args.iter().any(|a| self.code_in(a, seen)),
            _ => false,
        }
    }

    // How to clone each variable a closure captures, for when it is cloned itself.
    pub(super) fn captures(&mut self, body: &Expr) -> HashMap<String, String> {
        let mut found: Vec<(String, Ty)> = Vec::new();
        walk(body, &mut |e| {
            if let ExprKind::Path(p) = &e.kind {
                if let Some(n) = self.name_of(&p.segs[0]) {
                    found.push((n, self.own_ty(e)));
                }
            }
        });
        self.caught_types = found.iter().cloned().collect();
        let mut out = HashMap::new();
        for (n, t) in found {
            let plain = matches!(t, Ty::Ref(_)) || is_int(&con_name(&t)) || is_float(&con_name(&t));
            out.insert(n.clone(), if plain { n } else { format!("{}.deep_dup", n) });
        }
        out
    }

    // A `move` closure gets its own copy of what it uses; a Ruby closure would share the
    // variable. What it owns is dropped along with it.
    pub(super) fn own_captures(&mut self, code: String, mark: usize, depth: usize, is_move: bool) -> String {
        self.own_captures_from(code, mark, 0, depth, is_move)
    }

    // The same, but variables of the first `from` scopes stay where they are.
    pub(super) fn own_captures_from(&mut self, code: String, mark: usize, from: usize, depth: usize, is_move: bool) -> String {
        // Without `move`, it still takes what it uses up.
        let moved = std::mem::take(&mut self.moved);
        let used_up = |n: &String| moved.contains(n) || code.contains(&format!(".moved({}, {} = nil)", n, n)) || code.contains(&format!(".handed({}) {{ {} = nil }}", n, n));
        if !is_move && !self.used[mark..].iter().any(|n| used_up(n)) {
            return code;
        }
        let shared = self.loops.iter().any(|l| l.shares);
        let mut names: Vec<String> = Vec::new();
        let mut args: Vec<String> = Vec::new();
        let mut owned: Vec<String> = Vec::new();
        for n in self.used[mark..].to_vec() {
            let live = self.scopes.iter().take(depth).skip(from).any(|s| s.names.iter().any(|x| x.ruby == n));
            let drops = (self.whole.contains(&n) || n == "this") && self.scopes.iter().take(depth).skip(from).any(|s| s.drops.contains(&n));
            let is_mut = self.scopes.iter().take(depth).skip(from).any(|s| s.names.iter().any(|x| x.ruby == n && x.is_mut));
            // Dropped out here, while the closure lives on with the copy it took of some number in there.
            let is_mut = is_mut || self.scopes.iter().take(depth).any(|s| s.drops.contains(&n));
            let changes = shared || is_mut;
            if names.contains(&n) || !(live && (changes || drops) || drops && n == "this") || !is_move && !((drops || changes) && used_up(&n)) {
                continue;
            }
            self.stateful = self.stateful || changes || drops;
            args.push(match self.captured.get(&n) {
                Some(fields) if drops => format!("{}.part({})", n, fields),
                _ if drops => format!("Rust.moved({}, {} = nil)", n, n),
                Some(fields) if is_mut && self.caught_types.get(&n).map(|t| matches!(t, Ty::Con(_, _))).unwrap_or(false) => format!("{}.part({})", n, fields),
                _ => match self.caught_types.get(&n) {
                    // From here on the two change on their own.
                    Some(t) if is_mut && self.is_copy_object(t) => self.copied(&n, t),
                    _ => n.clone(),
                },
            });
            if drops {
                owned.push(n.clone());
                self.eats = self.eats || used_up(&n);
            }
            names.push(n);
        }
        if names.is_empty() {
            return code;
        }
        self.holds = true;
        let how = if self.lends { "lending" } else { "owning" };
        let body = if owned.is_empty() { code } else { format!("Rust.{}({}) {{ {} }}", how, code, self.drop_names(&owned).join("; ")) };
        if self.is_known("closures") {
            // Somebody clones closures. This one can say what a clone would start out with.
            let now: Vec<String> = names.iter().map(|n| self.caught.get(n).unwrap_or(n).clone()).collect();
            let all_copy = names.iter().all(|n| self.caught_types.get(n).map(|t| self.cx.is_copy(t)).unwrap_or(false) || self.captured.get(n).map(|f| f.is_empty() || f.starts_with("copy:")).unwrap_or(false));
            let maker = if all_copy { "copy_closure" } else { "closure" };
            return format!("Rust.{}({}) {{ |{}| [{}, -> {{ [{}] }}] }}", maker, args.join(", "), names.join(", "), body, now.join(", "));
        }
        format!("->({}) {}.({})", names.join(", "), braces("", &body), args.join(", "))
    }

    // A closure literal becomes a Ruby block, unless it returns early or owns what it captured:
    // then it has to stay a lambda.
    pub(super) fn block_arg(&mut self, e: &Expr, hollow: bool) -> (bool, String) {
        let outlived = std::mem::replace(&mut self.outlived, false);
        if let ExprKind::Closure(params, body, is_move) = &e.kind {
            let saved = self.saw_return;
            self.saw_return = false;
            let mark = self.used.len();
            let depth = self.scopes.len();
            let (ps, mut text) = self.closure_parts(e, params, body);
            if hollow && text != "nil" && !text.ends_with("\nnil") {
                text.push_str("\nnil");
            }
            let returns = self.saw_return;
            self.saw_return = saved;
            let list = if ps.is_empty() { "->".to_string() } else { format!("->({})", ps.join(", ")) };
            let code = format!("{} {}", list, braces("", &text));
            self.note_captures(e, body);
            if !outlived {
                self.moved.clear();
            }
            let owned = self.own_captures(code.clone(), mark, depth, *is_move);
            if owned != code {
                return (true, format!("&({})", owned));
            }
            if returns {
                return (true, format!("&{}", code));
            }
            return (false, format!(" {}", braces(&ps.join(", "), &text)));
        }
        let f = self.val(e);
        (true, if hollow { format!("&Rust.hollow({})", f) } else { format!("&{}", atom(&f)) })
    }
}
