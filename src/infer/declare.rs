// What the program and std declare, and types as they are written: `lower` turns them into those the checker works with.
use super::*;
use crate::consteval::Body;

impl Cx {
    pub fn declare(&mut self, p: &Program, user: bool) {
        for s in p.structs.iter().filter(|s| native(&s.name).is_empty()) {
            if user {
                self.user_types.insert(s.name.clone());
            }
            self.structs.insert(s.name.clone(), s.clone());
        }
        for e in &p.enums {
            if user {
                self.user_types.insert(e.name.clone());
            }
            self.enums.insert(e.name.clone(), e.clone());
        }
        for a in &p.aliases {
            self.aliases.insert(a.name.clone(), a.clone());
        }
        for t in &p.traits {
            self.traits.insert(t.name.clone(), t.clone());
            if !user {
                self.std_traits.insert(t.name.clone());
            }
            for f in &t.fns {
                self.iter_kinds = self.iter_kinds || user && f.self_kind != SelfKind::Static && OF_SOME_ITERS.iter().any(|(n, _)| *n == f.name);
                self.trait_methods.entry(f.name.clone()).or_insert_with(Vec::new).push(t.name.clone());
            }
        }
        if user {
            self.editions = p.editions.clone();
            self.new_tails = p.new_tails.clone();
            self.pinned = p.pinned.clone();
            self.closure_rets = p.closure_rets.clone();
            self.not_written = p.not_written.clone();
            self.pat_gens = p.pat_gens.clone();
            self.lengths = p.lengths.clone();
            self.fmt_scopes = p.fmt_scopes.clone();
            self.macro_since = p.macro_since.clone();
            self.of_std = p.of_std.clone();
            self.called_on = p.called_on.clone();
            self.trait_blocks = p.trait_blocks.clone();
            self.homes = p.homes.clone();
            if self.fine {
                self.inherit_lasting(p);
            }
            let mut seen = HashSet::new();
            for im in &p.impls {
                if let (Some(tr), Ty::Con(n, a)) = (&im.trait_ty, unborrowed(&im.self_ty)) {
                    self.iter_kinds = self.iter_kinds || n == "Iter" && a.len() == 3 && !seen.insert(con_name(tr));
                }
            }
            // A finer look costs time, so only where it decides something.
            let (chosen, methods) = self.chosen_by(p);
            self.iter_kinds |= chosen.contains("ExactSizeIterator") || chosen.contains("DoubleEndedIterator");
            if ["Send", "Sync", "Ord", "PartialOrd"].iter().any(|t| chosen.contains(*t)) {
                finer(APART);
            } else if chosen.contains("Clone") || chosen.contains("Copy") {
                finer(NAMED);
            }
            self.choosing = methods;
            for s in p.structs.iter().filter(|s| s.fields.iter().any(|f| has_proj(&f.ty)) && !s.generics.is_empty()) {
                self.scope = s.generics.clone();
                let fields = s.fields.iter().map(|f| FieldDef { ty: self.with_traits(&f.ty), ..f.clone() }).collect();
                if let Some(s) = self.structs.get_mut(&s.name) {
                    s.fields = fields;
                }
            }
            for e in p.enums.iter().filter(|e| e.variants.iter().any(|v| v.fields.iter().any(|f| has_proj(&f.ty)))) {
                self.scope = e.generics.clone();
                let lists: Vec<Vec<FieldDef>> = e.variants.iter().map(|v| v.fields.iter().map(|f| FieldDef { ty: self.with_traits(&f.ty), ..f.clone() }).collect()).collect();
                for (v, fields) in self.enums.get_mut(&e.name).unwrap().variants.iter_mut().zip(lists) {
                    v.fields = fields;
                }
            }
            self.scope = Vec::new();
        }
    }

    // `trait Sub: Any`: that lasts forever as well.
    fn inherit_lasting(&mut self, p: &Program) {
        self.homes.lasting.insert("Any".to_string(), Lasting { forever: true, ..Lasting::default() });
        let mut before = usize::MAX;
        loop {
            for t in &p.traits {
                for (i, s) in t.supers.iter().enumerate() {
                    let Some(above) = self.homes.lasting.get(&con_name(s)).cloned() else { continue };
                    let own = self.homes.lasting.entry(t.name.clone()).or_default();
                    let given = own.above.get(i).cloned().unwrap_or_default();
                    own.forever = own.forever || above.forever;
                    for l in above.by.iter().filter_map(|k| given.get(*k)) {
                        match l.parse() {
                            Ok(k) if !own.by.contains(&k) => own.by.push(k),
                            Ok(_) => {}
                            Err(_) => own.forever = own.forever || l == "static",
                        }
                    }
                }
            }
            let now = self.homes.lasting.values().map(|l| l.forever as usize + l.by.len()).sum();
            if now == before {
                return;
            }
            before = now;
        }
    }

    // `struct Buffer<T, N: Length<T>> { data: N::Array }`: that is <N as Length<T>>::Array. Once N is a type, nobody
    // could tell of which `Length<_>`.
    pub(super) fn with_traits(&self, t: &Ty) -> Ty {
        match t {
            Ty::Proj(b, name, None) => {
                let of = if let Ty::Con(p, _) = b.as_ref() { self.declared_trait(p, name).filter(|t| self.is_user_trait(&con_name(t))) } else { None };
                Ty::Proj(Box::new(self.with_traits(b)), name.clone(), of.map(Box::new))
            }
            _ => with_parts(t, &|x| self.with_traits(x)),
        }
    }

    pub fn is_user(&self, name: &str) -> bool {
        self.user_types.contains(name)
    }

    // Does this change behind a shared reference? One of std's types that do, by its name.
    pub fn is_cell(&self, name: &str) -> bool {
        (["Cell", "RefCell", "Mutex", "RwLock", "OnceCell", "OnceLock", "UnsafeCell", "Once"].contains(&name) || name.starts_with("Atomic")) && !self.is_user(name)
    }

    // A type whose `impl`s are Rust code, whoever wrote it.
    pub fn in_rust(&self, name: &str) -> bool {
        self.is_user(name) || !native(name).is_empty()
    }

    // Generics stand for themselves while signatures are read.
    pub fn open(&mut self, generics: &Vec<Generic>, self_ty: &Ty) {
        self.env = HashMap::new();
        self.scope = generics.clone();
        for g in generics {
            self.env.insert(g.name.clone(), Ty::Param(g.name.clone()));
        }
        self.env.insert("Self".to_string(), self_ty.clone());
    }

    // (std.rsi and src/std say `T` where the real std says `T: ?Sized`, and `T: Sized` where that matters.)
    pub fn lower_bounds(&self, generics: &Vec<Generic>, user: bool) -> Vec<Generic> {
        let mut out = Vec::new();
        for g in generics {
            let bounds = g.bounds.iter().map(|b| self.lower(b)).collect();
            out.push(Generic { name: g.name.clone(), bounds, const_ty: g.const_ty.clone(), default: None, maybe_unsized: g.maybe_unsized || !user && !g.bounds.iter().any(|b| is_con(b, "Sized")), called: g.called.clone() });
        }
        out
    }

    pub fn add_sig(&mut self, f: &Rc<FnDef>, owner: &str, trait_name: &str, trait_args: &Vec<Ty>, outer: &Vec<Generic>, user: bool, in_trait: bool) -> usize {
        let saved = self.env.clone();
        for g in &f.generics {
            self.env.insert(g.name.clone(), Ty::Param(g.name.clone()));
        }
        let mut all = outer.clone();
        all.extend(f.generics.clone());
        if let (Some(last), false) = (all.last_mut(), f.wheres.is_empty()) {
            last.bounds.extend(f.wheres.iter().cloned());
        }
        self.scope = all.clone();
        if in_trait {
            let args = outer.iter().map(|g| con(&g.name)).collect();
            self.scope.push(Generic { name: "Self".to_string(), bounds: vec![Ty::Con(trait_name.to_string(), args)], const_ty: None, default: None, maybe_unsized: false, called: String::new() });
        }
        let ret = self.lower(&f.ret);
        let sig = Sig {
            name: f.name.clone(),
            owner: owner.to_string(),
            trait_name: trait_name.to_string(),
            trait_args: trait_args.clone(),
            generics: all.iter().map(|g| g.name.clone()).collect(),
            n_impl: outer.len(),
            bounds: self.lower_bounds(&all, user && !is_lib_line(f.line)),
            self_kind: f.self_kind,
            self_ty: self.env["Self"].clone(),
            boxed: f.self_ty.as_ref().is_some_and(|t| is_mark(&self.lower(t), "Box")),
            recv: f.self_ty.as_ref().map(|t| self.lower(t)).filter(|t| !is_mark(t, "Box") && *t != self.env["Self"]),
            params: f.params.iter().map(|p| self.lower(p.ty.as_ref().unwrap())).collect(),
            never: f.ret == Ty::Param("!".to_string()),
            ret: if f.is_async { con1("Future", ret) } else { ret },
            rb: f.rb.clone(),
            user,
            has_body: f.body.is_some(),
            in_trait,
        };
        self.env = saved;
        let pinned = is_mark(&sig.self_ty, "Pin");
        self.sigs.push(Rc::new(sig));
        self.rnames.push(String::new());
        self.defs.push(Rc::clone(f));
        self.asks_caller = self.asks_caller || f.tracked || user && (trait_name == "Index" || trait_name == "IndexMut");
        let id = self.sigs.len() - 1;
        if owner.is_empty() {
            self.fns.insert(f.name.clone(), id);
        } else {
            self.methods.entry(format!("{}::{}", owner, f.name)).or_insert_with(Vec::new).push(id);
            if owner.ends_with('*') {
                self.for_any.insert(f.name.clone());
            }
            if user {
                if pinned && !crate::program::hands_on(f) {
                    self.for_pins.insert(f.name.clone());
                }
                *self.named.entry(f.name.clone()).or_insert(0) += 1;
                if trait_name.is_empty() && matches!(f.self_kind, SelfKind::Value | SelfKind::Mut) && (std_may_have(&f.name) || self.methods.contains_key(&format!("Iter::{}", f.name))) {
                    self.after_std.insert(f.name.clone());
                }
            }
        }
        id
    }

    pub fn add_impl(&mut self, im: &ImplDef, trait_name: &str, self_ty: &Ty, user: bool) {
        let mut assoc = Vec::new();
        for a in &im.assoc {
            assoc.push(FieldDef { name: a.name.clone(), ty: self.lower(&a.ty), seen_in: None });
        }
        let args = match &im.trait_ty {
            Some(Ty::Con(_, args)) => args.iter().map(|a| self.lower(a)).collect(),
            _ => Vec::new(),
        };
        let info = ImplInfo {
            trait_name: trait_name.to_string(),
            args,
            self_ty: self_ty.clone(),
            head: head_of(self_ty),
            bounds: self.lower_bounds(&im.generics, user && !is_lib_line(im.line)),
            assoc,
            user,
        };
        if user && !info.assoc.is_empty() && !tells_apart() {
            // `<*const T as Tr>::Out` and `<*mut T as Tr>::Out`, where both look the same.
            let types: Vec<String> = info.assoc.iter().map(|a| format!("{} {}", a.name, show(&a.ty))).collect();
            let (types, key) = (types.join(";"), format!("{}|{}", trait_name, alike(self_ty, &info.args, self.low)));
            if self.assoc_of.insert(key, types.clone()).is_some_and(|other| other != types) {
                finer(APART);
            }
        }
        // A `Pin<Box<T>>` with impls of its own, where a Pin is no more than what is in it: that is a T then, and a Box itself.
        let boxed_up = |t: &Ty| matches!(t, Ty::Con(n, args) if n == "Pin" && args.first().is_some_and(is_own));
        if user && !tells_apart() && !is_lib(trait_name) && has_inside(self_ty, &boxed_up) {
            self.for_boxed_pins.extend(im.fns.iter().map(|f| f.name.clone()));
            self.for_boxed_pins.extend(self.traits.get(trait_name).iter().flat_map(|t| t.fns.iter().map(|f| f.name.clone())));
        }
        if user && is_mark(self_ty, "Pin") && !(im.fns.len() == self.traits.get(trait_name).map_or(0, |t| t.fns.len()) && im.fns.iter().all(|f| crate::program::hands_on(f))) {
            self.pinned_traits.insert(trait_name.to_string());
        }
        for a in &info.assoc {
            self.with_assoc.entry(a.name.clone()).or_insert_with(Vec::new).push(info.clone());
        }
        // What an impl leaves to the trait is as much its own as what it writes.
        let around = is_own(self_ty) || is_mark(self_ty, "Pin") || matches!(self_ty, Ty::Ref(_) | Ty::RefMut(_) | Ty::Param(_));
        if let (true, Some(tr)) = (user && around, self.traits.get(trait_name)) {
            let left: Vec<String> = tr.fns.iter().filter(|f| f.body.is_some() && !im.fns.iter().any(|g| g.name == f.name)).map(|f| f.name.clone()).collect();
            if is_mark(self_ty, "Pin") {
                self.for_pins.extend(left.iter().cloned());
            }
            for name in left {
                *self.named.entry(name).or_insert(0) += 2; // see `by_rule`
            }
        }
        if user && !is_lib_line(im.line) && !self.own_trait(trait_name) && matches!(self_ty, Ty::Con(_, args) if self.is_user(&info.head) && args.iter().any(|a| !matches!(a, Ty::Param(_)))) {
            self.choosy.insert(trait_name.to_string());
        }
        if user {
            self.heads.entry(trait_name.to_string()).or_insert_with(HashSet::new).insert(info.head.clone());
        }
        self.impls.entry(trait_name.to_string()).or_insert_with(Vec::new).push(info);
    }

    // `const PLAIN: u8 = Config::PLAIN.encode(); impl Format<PLAIN> { .. }`: what PLAIN is takes functions that
    // are known only once everything has been read.
    pub fn name_constants(&mut self, last: bool) {
        let mut names: Vec<String> = self.too_soon.take().into_iter().collect();
        names.sort_by_key(|n| (n.len(), n.clone())); // the lengths in the order they are written
        let none = HashMap::new();
        let known: HashMap<String, Ty> = names.into_iter().map(|n| {
            let (e, body) = match n.strip_prefix("#?") {
                Some(k) => {
                    let e = &self.lengths[k.parse::<usize>().unwrap()];
                    (e, Body::Expr(e, ""))
                }
                None if last => {
                    let t = self.lower(&con(&n));
                    return (n, t);
                }
                None => (&self.const_vals[&n], Body::Const(&n, None)),
            };
            let v = if is_about_self(e) { None } else { self.constant_so_far(e, body, &none, true) };
            let t = v.map_or(con(&n), |v| con(&format!("#{}", v)));
            (n, t)
        }).filter(|(n, t)| {
            if is_con(t, n) && !last {
                self.too_soon.borrow_mut().insert(n.clone());
            }
            !is_con(t, n)
        }).collect();
        if known.is_empty() {
            return;
        }
        self.proved.borrow_mut().clear();
        self.projected.borrow_mut().clear();
        self.worked_out.borrow_mut().clear();
        let all = |list: &mut Vec<Ty>| list.iter_mut().for_each(|t| *t = subst_con(t, &known));
        for old in self.sigs.iter_mut().filter(|s| s.user) {
            let mut s = (**old).clone();
            s.self_ty = subst_con(&s.self_ty, &known);
            s.ret = subst_con(&s.ret, &known);
            s.recv = s.recv.as_ref().map(|t| subst_con(t, &known));
            all(&mut s.trait_args);
            all(&mut s.params);
            *old = Rc::new(s);
        }
        for i in self.impls.values_mut().chain(self.with_assoc.values_mut()).flatten().filter(|i| i.user) {
            i.self_ty = subst_con(&i.self_ty, &known);
            all(&mut i.args);
        }
        for c in self.const_list.values_mut().flatten() {
            c.self_ty = subst_con(&c.self_ty, &known);
            all(&mut c.trait_args);
        }
        for t in self.consts.values_mut() {
            *t = subst_con(t, &known);
        }
    }

    // The bounds that decide whose method or constant it is: `impl<T: Clone> Yes for W<T>`, or one without a trait, next to
    // `impl<T> No for &W<T>` or `impl<T> No for T`, where No has something by the same name.
    fn chosen_by(&self, p: &Program) -> (HashSet<String>, HashSet<String>) {
        let names = |im: &ImplDef| -> Vec<String> {
            let of = im.trait_ty.as_ref().and_then(|t| p.traits.iter().find(|d| d.name == con_name(t)));
            match of {
                Some(t) => t.fns.iter().map(|f| f.name.clone()).chain(t.consts.iter().map(|c| c.name.clone())).collect(),
                None if im.trait_ty.is_some() => Vec::new(),
                None => im.fns.iter().map(|f| f.name.clone()).chain(im.consts.iter().map(|c| c.name.clone())).collect(),
            }
        };
        let mut others: HashMap<String, Vec<(&ImplDef, String)>> = HashMap::new();
        for im in p.impls.iter().filter(|im| im.trait_ty.is_some()) {
            for name in names(im) {
                others.entry(name).or_insert_with(Vec::new).push((im, con_name(unborrowed(&im.self_ty))));
            }
        }
        let (mut found, mut methods) = (HashSet::new(), HashSet::new());
        for im in &p.impls {
            let bounds = bounds_in(&im.generics);
            if bounds.is_empty() {
                continue;
            }
            let (tr, head) = (im.trait_ty.as_ref().map(con_name), con_name(unborrowed(&im.self_ty)));
            let rival = |(o, h): &(&ImplDef, String)| o.trait_ty.as_ref().map(con_name) != tr && (*h == head || matches!(unborrowed(&o.self_ty), Ty::Param(_)));
            for name in names(im) {
                for (o, _) in others.get(&name).into_iter().flatten().filter(|r| rival(r)) {
                    // What the other one asks for as well does not decide.
                    let same: Vec<String> = bounds_in(&o.generics).iter().map(|(_, b)| con_name(b)).collect();
                    let deciding: Vec<String> = bounds.iter().map(|(_, b)| con_name(b)).filter(|b| !same.contains(b)).collect();
                    if !deciding.is_empty() {
                        methods.insert(format!("{}.{}", tr.clone().unwrap_or_default(), name));
                        methods.extend(tr.clone());
                        found.extend(deciding);
                    }
                }
            }
        }
        (found, methods)
    }

    // Which of std's iterators `name` of an `owner` gives, called on a `recv`. One without a kind is an `impl Iterator`,
    // or a `dyn` one, or what comes out of a parameter: nobody can ask those for more. See `OF_SOME_ITERS`.
    pub(super) fn with_kind(&self, owner: &str, name: &str, recv: &Ty, r: Ty) -> Ty {
        // (What is in a Box stays there.)
        let Ty::Con(n, args) = self.own(&r) else { return r };
        if n != "Iter" || args.len() > 2 || self.is_written_as_param(recv) {
            return r;
        }
        // `into_iter` goes by the reference that is next to the list, and a slice has no other.
        let mut from = self.shallow(recv);
        let mut each = if is_slice(&from) && !is_own(&self.own(recv)) { "Iter" } else { "IntoIter" };
        while let Ty::Ref(x) | Ty::RefMut(x) = &from {
            each = if let Ty::Ref(_) = &from { "Iter" } else { "IterMut" };
            from = self.shallow(x);
        }
        let made = camel(name);
        let each = if name == "into_iter" { each } else { made.as_str() };
        let from_name = con_name(&from);
        let kind = match from_name.as_str() {
            // (That is a `&mut` to it, and rustc looks for methods accordingly: see `Cx::search_contested`.)
            "Iter" if name == "by_ref" => format!("&mut {}", payload(&from).get(2).map(con_name).unwrap_or_default()),
            _ if owner == "iter" => format!("iter::{}", made),
            "Iter" if ["into_iter", "clone"].contains(&name) => match payload(&from).get(2) {
                Some(k) => con_name(k),
                None => return r,
            },
            "Iter" | "Range" | "RangeInclusive" | "RangeFrom" => format!("iter::{}", made),
            "str" | "String" if name == "drain" => "string::Drain".to_string(),
            "str" | "String" => format!("str::{}", made),
            "Vec" if name == "drain" || each == "IntoIter" => format!("vec::{}", each),
            "Array" if each == "IntoIter" => "array::IntoIter".to_string(),
            "Vec" | "Array" => format!("slice::{}", each),
            "Option" => format!("option::{}", each),
            "Result" => format!("result::{}", each),
            "HashMap" => format!("hash_map::{}", each),
            "BTreeMap" => format!("btree_map::{}", each),
            "HashSet" => format!("hash_set::{}", each),
            "BTreeSet" => format!("btree_set::{}", each),
            "VecDeque" => format!("vec_deque::{}", each),
            "LinkedList" => format!("linked_list::{}", each),
            _ if owner == "Iter" => format!("iter::{}", made),
            _ if matches!(&from, Ty::Con(_, _)) => format!("{}::{}", from_name.trim_start_matches("std::"), each),
            _ => return r,
        };
        let how = args.get(1).cloned().unwrap_or(con("_"));
        let how = match from_name.as_str() {
            "Array" if self.shots && each == "IntoIter" => Ty::Con("many".to_string(), vec![payload(&from)[1].clone()]),
            "Iter" if self.shots && ["map", "filter", "filter_map", "cloned", "copied", "by_ref", "into_iter", "clone"].contains(&name) => match one_at_most(&self.exact(&from), &|_| false) {
                Some(true) => con("one"),
                _ if matches!(payload(&from).get(2), Some(Ty::Con(k, _)) if k.starts_with("impl#")) => return Ty::Con(n.clone(), vec![args[0].clone(), how, payload(&from)[2].clone()]),
                _ => how,
            },
            _ => how,
        };
        Ty::Con(n.clone(), vec![args[0].clone(), how, con(&kind)])
    }

    // The same for what a path leads to, `str::chars`.
    pub(super) fn kind_by_path(&self, f: &Expr, on: Option<&Ty>, r: Ty) -> Ty {
        match self.calls.get(&f.id).map(|c| &self.sigs[c.sig]) {
            Some(s) if !s.user => self.with_kind(&s.owner, &s.name, on.unwrap_or(&unit()), r),
            Some(_) if self.shots => self.of_whom(&self.calls[&f.id], r),
            _ => r,
        }
    }

    // An `impl Iterator` that a function of the program's returns: std sees what it is, so note whose it is. See `one_at_most`.
    pub(super) fn of_whom(&self, c: &Callee, r: Ty) -> Ty {
        match self.raw(&r) {
            Ty::Con(n, args) if n == "object" => Ty::Con(n, vec![self.of_whom(c, args[0].clone()), args[1].clone()]),
            Ty::Con(n, args) if n == "Iter" && args.len() == 1 && matches!(self.own(&self.sigs[c.sig].ret), Ty::Con(m, of) if m == "Iter" && of.len() == 1) => {
                let by = [c.args.clone(), vec![c.self_ty.clone()]].concat();
                Ty::Con(n, vec![args[0].clone(), con("_"), Ty::Con(format!("impl#{}", c.sig), by)])
            }
            _ => r,
        }
    }

    pub fn lower(&self, t: &Ty) -> Ty {
        self.lower_in(t, &self.env)
    }

    // The same for a function type or a trait object of which it has to be known what lifetimes it has.
    fn lower_closely(&self, t: &Ty, env: &HashMap<String, Ty>) -> Ty {
        let around = self.binders.get();
        self.binders.set(around + 1);
        let t = match t {
            Ty::Fn(args, r) => match &**r {
                Ty::Con(n, how) if n == "of~" => {
                    let r = Ty::Con(n.clone(), vec![self.lower_in(&how[0], env), how[1].clone(), how[2].clone()]);
                    Ty::Fn(args.iter().map(|a| self.lower_in(a, env)).collect(), Box::new(r))
                }
                _ => Ty::Fn(args.iter().map(|a| self.lower_in(a, env)).collect(), Box::new(self.lower_in(r, env))),
            },
            t => self.lower_plainly(t, env),
        };
        self.binders.set(around);
        let t = settle(&t, &self.homes, around + 1);
        if around == 0 { without_lives(&t) } else { t }
    }

    fn lower_finely(&self, t: &Ty, env: &HashMap<String, Ty>) -> Ty {
        let within = self.binders.get() > 0;
        match t {
            Ty::Fn(_, _) => self.lower_closely(t, env),
            Ty::Con(n, _) if n.starts_with("dyn ") => self.lower_closely(t, env),
            Ty::Con(n, args) if n == "='" => Ty::Con(n.clone(), args.clone()),
            Ty::Con(n, _) if within && env.contains_key(n) => foreign(env[n].clone()),
            // Whatever a `T::Item` is, it has nothing to do with the function type it is in.
            Ty::Proj(_, _, _) if within => {
                let around = self.binders.replace(0);
                let t = self.lower_plainly(t, env);
                self.binders.set(around);
                foreign(t)
            }
            Ty::Con(n, _) if within && self.aliases.get(n).is_some_and(|a| !a.lives.is_empty()) => self.lower_in(&Ty::Tag(vec!["'_"; self.aliases[n].lives.len()].join(" "), Box::new(t.clone())), env),
            Ty::Tag(n, x) if is_life(n) && !within => self.lower_in(x, env),
            Ty::Tag(n, x) if is_life(n) => {
                if let Some(a) = match &**x { Ty::Con(name, _) => self.aliases.get(name), _ => None } {
                    if !a.lives.is_empty() {
                        let given = n.split(' ').map(|l| if l == "'_" { self.life_left_out() } else { l.to_string() });
                        let names = a.lives.iter().cloned().zip(given).collect();
                        return self.lower_in(&rename(&self.alias_body(a, x, env), &names), &HashMap::new());
                    }
                }
                // The argument of an alias comes by twice, and a trait object that says its lifetimes in a tag is through already.
                let settled = is_settled_object(x);
                Ty::Tag(n.clone(), Box::new(if settled { self.lower_plainly(x, env) } else { self.lower_in(x, env) }))
            }
            _ => self.lower_plainly(t, env),
        }
    }

    fn life_left_out(&self) -> String {
        self.serial.set(self.serial.get() + 1);
        left_out(self.binders.get(), self.serial.get())
    }

    // What an alias stands for with these arguments, itself not lowered yet.
    fn alias_body(&self, a: &AliasDef, t: &Ty, env: &HashMap<String, Ty>) -> Ty {
        let Ty::Con(_, args) = t else { return t.clone() };
        let mut map = HashMap::new();
        for (g, arg) in a.generics.iter().zip(args) {
            let t = self.lower_in(arg, env);
            // `type F<T> = fn(T, &T)`: what is behind a T lives as long as it does wherever that F is written.
            let t = if !self.fine { t } else if self.binders.get() == 0 { foreign(t) } else { with_all_lives(&t, &self.homes, &|| self.life_left_out()) };
            map.insert(g.name.clone(), t);
        }
        for g in a.generics.iter().skip(args.len()) {
            let t = g.default.as_ref().map(|d| self.lower_in(&subst_con(d, &map), env)).unwrap_or(con("_"));
            map.insert(g.name.clone(), t);
        }
        if a.generics.is_empty() && !args.is_empty() {
            return Ty::Con(con_name(&a.ty), args.clone());
        }
        subst_con(&a.ty, &map)
    }

    // The same, once `lower_finely` has seen to it.
    fn lower_plainly(&self, t: &Ty, env: &HashMap<String, Ty>) -> Ty {
        self.seen_to.set(true);
        self.lower_in(t, env)
    }

    pub fn lower_in(&self, t: &Ty, env: &HashMap<String, Ty>) -> Ty {
        if self.fine && !self.seen_to.replace(false) {
            return self.lower_finely(t, env);
        }
        match t {
            Ty::Con(name, args) => {
                if let Some(t) = env.get(name) {
                    return t.clone();
                }
                if args.is_empty() && self.const_vals.contains_key(name) && !self.structs.contains_key(name) && !self.enums.contains_key(name) {
                    // `[u8; TAIL_BYTES]`
                    let n = self.constant_in(Body::Const(name, None), &HashMap::new());
                    let failed = self.gave_up.replace(false);
                    let n = n.filter(|_| !failed);
                    if self.reading && n.is_none() {
                        self.too_soon.borrow_mut().insert(name.clone());
                    }
                    return n.map(|n| con(&format!("#{}", n))).unwrap_or(t.clone());
                }
                if name.starts_with("#?") {
                    let k: usize = name[2..].parse().unwrap();
                    // `[T; N * 2]` waits until N is known.
                    let n = self.constant_in(Body::Expr(&self.lengths[k], ""), env);
                    let failed = self.gave_up.replace(false);
                    if self.reading && failed {
                        self.too_soon.borrow_mut().insert(name.clone());
                    }
                    return n.filter(|_| !failed).map(|n| con(&format!("#{}", n))).unwrap_or(t.clone());
                }
                if args.len() == 3 && !self.iter_kinds && name == "Iter" {
                    let plain = ["_", "one", "many"].contains(&con_name(&args[1]).as_str());
                    return Ty::Con(name.clone(), args[..if plain { 1 } else { 2 }].iter().map(|a| self.lower_in(a, env)).collect());
                }
                if let Some(a) = self.aliases.get(name) {
                    let body = self.alias_body(a, t, env);
                    // (One that nobody wrote may be about the `T` or `Self` of whoever uses it.)
                    return if a.generics.is_empty() && (!args.is_empty() || name.starts_with("Item#")) { self.lower_in(&body, env) } else { self.lower_in(&body, &HashMap::new()) };
                }
                // (No guards: then Ruby finds the arm by one look into a table.)
                match name.as_str() {
                    "LazyCell" | "LazyLock" => if !args.is_empty() {
                        let (cell, lock) = self.lazy.get();
                        self.lazy.set((cell || name == "LazyCell", lock || name == "LazyLock"));
                        return con1(name, con1("Lazy", self.lower_in(&args[0], env)));
                    }
                    "ControlFlow" => if args.len() == 1 {
                        return Ty::Con(name.clone(), vec![self.lower_in(&args[0], env), unit()]);
                    }
                    "ScopedJoinHandle" => if args.len() == 1 {
                        return con1("JoinHandle", self.lower_in(&args[0], env));
                    }
                    "c_int" => return con("i32"),
                    "c_uint" => return con("u32"),
                    "c_long" | "c_longlong" => return con("i64"),
                    "c_double" => return con("f64"),
                    "c_float" => return con("f32"),
                    "c_char" | "c_schar" => return con("i8"),
                    "c_uchar" => return con("u8"),
                    "c_short" => return con("i16"),
                    "c_ushort" => return con("u16"),
                    "c_ulong" | "c_ulonglong" => return con("u64"),
                    // Without anyone looking at addresses, a raw pointer is as good as `&mut`; null is nil.
                    "*ptr" | "NonNull" => if !self.low {
                        return mut_to(self.lower_in(&args[0], env));
                    }
                    _ => {}
                }
                let mut out: Vec<Ty> = args.iter().map(|a| self.lower_in(a, env)).collect();
                if let Some(tr) = name.strip_prefix("dyn ") {
                    // `dyn Rows<T, Item = T>`, where `trait Rows<T>: Iterator<Item = T>`, is a `dyn Rows<T>`.
                    out.retain(|a| !is_binding(a) || !self.supers_say(tr, &con_name(a), 0));
                }
                // `Grid<T>` may leave out parameters that have a default.
                let generics = if let Some(s) = self.structs.get(name) {
                    &s.generics
                } else if let Some(e) = self.enums.get(name) {
                    &e.generics
                } else {
                    return Ty::Con(name.clone(), out);
                };
                if out.len() < generics.len() && generics[out.len()].default.is_some() {
                    let mut map: HashMap<String, Ty> = generics.iter().map(|g| g.name.clone()).zip(out.iter().cloned()).collect();
                    for g in generics.iter().skip(args.len()) {
                        let t = g.default.as_ref().map(|d| self.lower_in(d, &map)).unwrap_or(con("_"));
                        map.insert(g.name.clone(), t.clone());
                        out.push(t);
                    }
                }
                Ty::Con(name.clone(), out)
            }
            Ty::Ref(inner) => ref_to(self.lower_in(inner, env)),
            Ty::RefMut(inner) => mut_to(self.lower_in(inner, env)),
            Ty::Tag(n, inner) => Ty::Tag(n.clone(), Box::new(self.lower_in(inner, env))),
            Ty::Fn(args, ret) => {
                Ty::Fn(args.iter().map(|a| self.lower_in(a, env)).collect(), Box::new(self.lower_in(ret, env)))
            }
            Ty::Proj(base, name, of) => {
                let b = self.lower_in(base, env);
                let of = match (of, &b) {
                    (Some(t), _) => Some(Box::new(self.lower_in(t, env))),
                    // Signatures are read before anything is concrete: only the bounds can tell.
                    (None, Ty::Param(p)) => self.declared_trait(p, name).map(|t| Box::new(self.lower_in(&t, env))),
                    (None, Ty::Con(g, args)) if g == "gat~" => match &args[0] {
                        Ty::Param(p) => self.declared_trait(p, name).map(|t| Box::new(self.lower_in(&t, env))),
                        _ => None,
                    },
                    (None, Ty::Var(_)) => match base.as_ref() {
                        // A field's type, in a struct whose arguments are still to be found out.
                        Ty::Con(p, _) => self.declared_trait(p, name).map(|t| Box::new(self.lower_in(&t, env))),
                        _ => None,
                    },
                    (None, _) => None,
                };
                self.projection(b, name, of)
            }
            other => other.clone(),
        }
    }

    // Does a trait above this one come with that binding, `=Item`?
    fn supers_say(&self, tr: &str, binding: &str, depth: usize) -> bool {
        let Some(def) = self.traits.get(tr).filter(|_| depth < 8) else { return false };
        def.supers.iter().any(|s| binding == "=Item" && b_item(s).is_some() || payload(s).iter().any(|a| con_name(a) == binding) || self.supers_say(&con_name(s), binding, depth + 1))
    }

    // `M::Output<T>` may be a `()` that has forgotten its T. A tag remembers it, so that where one of
    // them has to be another, their Ts are the same.
    pub(super) fn projection_with(&self, whole: Ty, name: &str, of: Option<Box<Ty>>) -> Ty {
        let Ty::Con(_, args) = &whole else { return whole };
        if self.reading {
            return Ty::Proj(Box::new(whole), name.to_string(), of); // what it is instead says less
        }
        let given = args[1..].to_vec();
        match self.projection(args[0].clone(), name, of) {
            Ty::Proj(_, name, of) => Ty::Proj(Box::new(whole), name, of),
            t => {
                let places: HashMap<String, Ty> = given.iter().enumerate().map(|(i, t)| (format!("gat#{}", i), t.clone())).collect();
                let t = self.renormalize(&subst_con(&t, &places));
                self.serial.set(self.serial.get() + 1);
                let n = self.serial.get();
                self.gats.borrow_mut().insert(n, (format!("{}::{}", show(&self.full(&args[0])), name), given));
                Ty::Tag(format!("gat~{}", n), Box::new(t))
            }
        }
    }

    // <base as of>::name, worked out if it can be.
    pub(super) fn projection(&self, base: Ty, name: &str, of: Option<Box<Ty>>) -> Ty {
        // `type Doubles<I> = By<I, <I as Iterator>::Item>`, and only `Doubles::new(..)` was written.
        if is_con(&base, "_") {
            return base;
        }
        if is_con(&base, "gat~") {
            return self.projection_with(base, name, of);
        }
        let tag = self.tag_of(&base);
        let of = match (of, &tag) {
            (None, Some(tag)) => self.assoc_trait(tag, name).map(|t| Box::new(t)),
            (of, _) => of,
        };
        match self.project(&base, name, of.as_deref()) {
            Some(t) => match tag {
                Some(tag) => self.with_tag(&tag, name, t),
                None => t,
            },
            None => Ty::Proj(Box::new(base), name.to_string(), of),
        }
    }

    // Which of the bounds on `param` has an associated type called `name`.
    pub(super) fn declared_trait(&self, param: &str, name: &str) -> Option<Ty> {
        for (of, bound) in bounds_in(&self.scope) {
            if of != Ty::Param(param.to_string()) && !is_con(&of, param) {
                continue;
            }
            let mut todo = vec![bound];
            let mut seen = 0;
            while seen < todo.len() {
                let b = todo[seen].clone();
                seen += 1;
                if let (Ty::Fn(_, _), "Output") = (&b, name) {
                    return Some(con("FnOnce")); // `F::Output`: not that of nom's `impl Parser for F`
                }
                if let Ty::Con(tr, args) = &b {
                    if let Some(def) = self.traits.get(tr) {
                        if def.assoc.iter().any(|a| a.name == name) {
                            return Some(b.clone());
                        }
                        let map: HashMap<String, Ty> = def.generics.iter().map(|g| g.name.clone()).zip(args.iter().cloned()).collect();
                        for s in &def.supers {
                            let s = subst_con(s, &map);
                            if !todo.contains(&s) {
                                todo.push(s);
                            }
                        }
                    } else if std_assoc(tr, name) {
                        return Some(b.clone());
                    }
                }
            }
        }
        None
    }
}
