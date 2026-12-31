// Paths, constructors, and calls of functions.
use super::*;

// What `Box::` has that takes a Box, of any allocator.
const OF_A_BOX: [&str; 8] = ["into_raw", "into_raw_with_allocator", "into_non_null_with_allocator", "leak", "as_ptr", "as_mut_ptr", "allocator", "into_inner"];

impl Cx {
    // The same for a path that stands for a value. `struct Tok { .. }` leaves that name to a function.
    pub fn value_ctor(&mut self, canon: &Vec<String>) -> Option<Ctor> {
        let c = self.ctor(canon)?;
        if c.variant.is_empty() && c.shape == Shape::Named { None } else { Some(c) }
    }

    // What is in front of `{ x: 1 }`, which may also be a type that belongs to another: `Self::Config { .. }`,
    // which is `known`.
    pub fn braces_ctor(&mut self, canon: &Vec<String>, known: Option<&Ty>) -> Option<Ctor> {
        if let Some(c) = self.ctor(canon) {
            return Some(c);
        }
        // `Current::<A, B> {}` with `type Current<A, B> = <B as Okay<A>>::Current`
        let projects = self.aliases.get(&canon[canon.len() - 1]).is_some_and(|a| matches!(a.ty, Ty::Proj(_, _, _)));
        let t = self.lower(known.filter(|_| canon.len() == 2 || projects)?);
        let t = self.holes(&t);
        let c = self.ctor(&vec![con_name(&strip(&self.shallow(&t)))])?;
        self.unify(&c.ty, &strip(&t));
        Some(c)
    }

    // The type that `Current::<A, B>` stands for, if that is an alias.
    pub(super) fn by_alias(&self, p: &Path) -> Option<Ty> {
        let last = p.canon.last().filter(|n| p.owner.is_none() && self.aliases.contains_key(*n))?;
        Some(Ty::Con(last.clone(), p.gens.clone()))
    }

    // `IResult::Err(x)`, `CapacityError::new(x)`: in an expression, a parameter's default means nothing.
    fn wide(&self, name: &str) -> Ty {
        let n = self.aliases.get(name).map(|a| a.generics.len()).or(self.structs.get(name).map(|s| s.generics.len()));
        Ty::Con(name.to_string(), vec![con("_"); n.or(self.enums.get(name).map(|e| e.generics.len())).unwrap_or(0)])
    }

    pub fn ctor(&mut self, canon: &Vec<String>) -> Option<Ctor> {
        let mut last = canon[canon.len() - 1].clone();
        let mut owner = if canon.len() > 1 { canon[canon.len() - 2].clone() } else { String::new() };
        let mut given: Option<Ty> = None;
        if owner == "Self" || self.aliases.contains_key(&owner) {
            let t = self.lower(&self.wide(&owner));
            owner = con_name(&t);
            given = Some(t);
        }
        // A variant may go by the name of an alias.
        let variant = self.enums.get(&owner).is_some_and(|e| e.variants.iter().any(|v| v.name == last));
        if !variant && (last == "Self" || self.aliases.contains_key(&last)) {
            let t = self.lower(&self.wide(&last));
            last = con_name(&t);
            given = Some(t);
        }
        if owner.is_empty() {
            owner = match last.as_str() {
                "Some" | "None" => "Option".to_string(),
                "Ok" | "Err" => "Result".to_string(),
                _ => owner,
            };
        }
        let mut found: Option<(String, Vec<Generic>, Vec<FieldDef>, Shape, String)> = None;
        if let Some(e) = self.enums.get(&owner) {
            if let Some(v) = e.variants.iter().find(|v| v.name == last) {
                found = Some((owner.clone(), e.generics.clone(), v.fields.clone(), v.shape, last.clone()));
            }
        }
        // `B::Z`, `Self::Z` and `T::Z` are constants, whatever struct Z there may be.
        let first = &canon[canon.len().max(2) - 2];
        let of_type = canon.len() > 1 && (first == "Self" || self.env.contains_key(first)) || self.enums.contains_key(&owner) || self.structs.contains_key(&owner) || self.traits.contains_key(&owner) || self.env.contains_key(&owner) || is_int(&owner) || is_float(&owner);
        if found.is_none() && !of_type {
            if let Some(s) = self.structs.get(&last) {
                found = Some((last.clone(), s.generics.clone(), s.fields.clone(), s.shape, String::new()));
            }
        }
        let (name, generics, fields, shape, variant) = found?;
        let mut args = Vec::new();
        for _ in &generics {
            args.push(self.fresh());
        }
        let atomic = self.fine && name == "Ordering" && !["Less", "Equal", "Greater"].contains(&variant.as_str());
        let ty = Ty::Con(name, args.clone());
        let ty = if atomic { con1("atomic", ty) } else { ty };
        if let Some(g) = &given {
            let g = self.holes(g);
            self.unify(&ty, &g);
        }
        let mut typed = Vec::new();
        for f in &fields {
            typed.push(FieldDef { name: f.name.clone(), ty: self.field_ty(&generics, &args, &f.ty), seen_in: None });
        }
        // `struct Guard<T, F: FnMut(&mut T)>`: what a closure given for F is passed.
        for (g, a) in generics.iter().zip(&args) {
            for b in &g.bounds {
                if let Ty::Fn(_, _) = b {
                    let f = self.field_ty(&generics, &args, b);
                    let f = self.some_fn(f);
                    self.unify(a, &f);
                }
            }
        }
        Some(Ctor { ty, fields: typed, shape, variant })
    }

    pub fn field_ty(&mut self, generics: &Vec<Generic>, args: &Vec<Ty>, t: &Ty) -> Ty {
        let mut env = HashMap::new();
        for (g, a) in generics.iter().zip(args) {
            env.insert(g.name.clone(), a.clone());
        }
        let saved = std::mem::replace(&mut self.env, env);
        let scope = std::mem::replace(&mut self.scope, generics.clone());
        let lowered = self.lower(t);
        self.env = saved;
        self.scope = scope;
        self.holes(&lowered)
    }

    pub(super) fn inst(&mut self, id: usize, self_ty: Option<Ty>, gens: &Vec<Ty>) -> Inst {
        let mut sig = self.sigs[id].clone();
        if !sig.user && self_ty.as_ref().map(|t| is_arc(&self.raw(t))).unwrap_or(false) {
            let mut own = (*sig).clone();
            own.ret = arced(&own.ret);
            own.params = own.params.iter().map(|p| arced(p)).collect();
            sig = Rc::new(own);
        }
        if let (false, "to_owned", Some(Ty::Con(n, a))) = (sig.user, sig.name.as_str(), self_ty.as_ref().map(|t| self.raw(t)).filter(is_slice)) {
            sig = Rc::new(Sig { ret: Ty::Con(n, vec![a[0].clone()]), ..(*sig).clone() }); // a Vec
        }
        if self.low && sig.user && !matches!(&sig.ret, Ty::Param(_) | Ty::Var(_)) {
            let ret = unnamed_closures(&sig.ret);
            if ret != sig.ret {
                sig = Rc::new(Sig { ret, ..(*sig).clone() });
            }
        }
        let mut map = HashMap::new();
        for g in &sig.generics {
            let v = self.fresh();
            map.insert(g.clone(), v);
        }
        if !gens.is_empty() {
            let own: Vec<String> = sig.generics.iter().skip(sig.n_impl).filter(|g| !g.starts_with("impl#")).cloned().collect();
            for (g, t) in own.iter().zip(gens) {
                let lowered = self.lower(t);
                let t = self.holes(&lowered);
                map.insert(g.clone(), t);
            }
        }
        let st = match &self_ty {
            Some(s) => {
                if sig.self_ty == Ty::Param("Self".to_string()) {
                    s.clone()
                } else {
                    let pattern = subst(&sig.self_ty, &map);
                    let pattern = self.holes(&pattern);
                    let mut s = self.raw(s);
                    while is_own(&s) && !is_own(&pattern) && !matches!(pattern, Ty::Var(_)) {
                        s = self.raw(&peel_one(&s));
                    }
                    self.unify(&pattern, &s);
                    pattern
                }
            }
            None => {
                let t = subst(&sig.self_ty, &map);
                if t == Ty::Param("Self".to_string()) { self.fresh() } else { self.holes(&t) }
            }
        };
        map.insert("Self".to_string(), st.clone());
        // `Fast::default()`, where `type Fast<K, V> = HashMap<K, V, Fx>`: std's impl is for any hasher, and
        // the type says which.
        if let ("HashMap" | "HashSet", "default" | "from_iter", false, Some(t)) = (sig.owner.as_str(), sig.name.as_str(), sig.user, &self_ty) {
            if let (Ty::Con(_, all), Some(s)) = (self.raw(t), map.get("S").cloned()) {
                if all.len() > (if sig.owner == "HashMap" { 2 } else { 1 }) {
                    self.unify(&s, &all[all.len() - 1]);
                }
            }
        }
        if let ("from_iter", false, Some(item)) = (sig.name.as_str(), sig.user, map.get("U")) {
            self.pending.push(Pending::Collect(st.clone(), item.clone())); // `Option::from_iter(it)`: as for collect()
        }
        if sig.in_trait {
            let object = self.shallow(&strip(&st));
            let own: Vec<Ty> = self.traits.get(&sig.trait_name).map(|def| def.generics.iter().filter_map(|g| map.get(&g.name).cloned()).collect()).unwrap_or_default();
            let plain = own.is_empty();
            if !plain && matches!(object, Ty::Fn(_, _) | Ty::Con(_, _)) {
                // `number.map(..)`, for a function: which `Parser<T>` it is, its signature says. For anything else its
                // impl does, and a `dyn Parser<i64>` says so itself.
                self.pending.push(Pending::Bound(object, Ty::Con(sig.trait_name.clone(), own)));
                self.solve_pending();
            }
            if plain && self.is_user_trait(&sig.trait_name) {
                // A default method: which impl it comes along with can say more about both.
                self.pending.push(Pending::Bound(st.clone(), Ty::Con(sig.trait_name.clone(), Vec::new())));
            }
        }
        if let ("Cow", "from", Ty::Con(_, of), false) = (sig.owner.as_str(), sig.name.as_str(), &st, sig.user) {
            self.pending.push(Pending::CowFrom(map["U"].clone(), of[0].clone()));
        }
        for (target, b) in &bounds_in(&sig.bounds) {
            let of = match target {
                Ty::Param(n) => map[n].clone(),
                // `where T::Item: Into<X>`
                other => {
                    let t = subst(other, &map);
                    self.holes(&t)
                }
            };
            match b {
                Ty::Fn(_, _) => {
                    let f = subst(b, &map);
                    let f = self.holes(&f);
                    // What std does with a function is written in Ruby, and that only wants to call it.
                    let f = if sig.user { self.some_fn(f) } else { f };
                    let f = match &f {
                        Ty::Con(n, how) if self.fine && sig.bounds.iter().any(|g| *target == Ty::Param(g.name.clone()) && g.bounds.contains(&con("FnOnce"))) => Ty::Con(n.clone(), [how.clone(), vec![con("once")]].concat()),
                        _ => f,
                    };
                    self.unify(&of, &f);
                }
                Ty::Con(n, args) if n == "Iterator" || n == "IntoIterator" => {
                    if !args.is_empty() {
                        let item = subst(&args[0], &map);
                        let item = self.holes(&item);
                        self.pending.push(Pending::Item(of, item));
                    }
                }
                Ty::Con(n, _) if n == "SliceIndex" => {
                    self.pending.push(Pending::Assoc(of, "=Idx".to_string(), None, con("usize")));
                }
                Ty::Con(n, args) if n == "RangeBounds" && args.len() == 1 => {
                    let item = subst(&args[0], &map);
                    let item = self.holes(&item);
                    self.pending.push(Pending::Assoc(of, "=Idx".to_string(), None, item));
                }
                Ty::Con(tr, args) => {
                    if self.traits.contains_key(tr) || tr == "Into" || tr == "TryInto" || tr == "FromIterator" || tr == "Extend" || tr == "Borrow" || (tr == "AsRef" || tr == "AsMut") && args.iter().any(is_slice) || tr == "PartialEq" && !args.is_empty() || tr == "From" && self.is_user(&con_name(&self.shallow(&of))) || OPEN_TO_ALL.contains(&tr.as_str()) && self.impls.contains_key(tr) || self.choosy.contains(tr) {
                        let wanted: Vec<Ty> = args.iter().filter(|a| !is_binding(a)).map(|a| subst(a, &map)).collect();
                        let mut open = Vec::new();
                        for a in &wanted {
                            open.push(self.holes(a));
                        }
                        self.pending.push(Pending::Bound(of.clone(), Ty::Con(tr.clone(), open)));
                    }
                    for a in args {
                        if is_binding(a) {
                            if let Ty::Con(n, inner) = a {
                                let t = subst(&inner[0], &map);
                                let t = self.holes(&t);
                                let of_trait = subst(&Ty::Con(tr.clone(), args.iter().filter(|a| !is_binding(a)).cloned().collect()), &map);
                                self.pending.push(Pending::Assoc(of.clone(), n[1..].to_string(), Some(Box::new(of_trait)), t));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        let mut params = Vec::new();
        for p in &sig.params {
            let t = subst(p, &map);
            params.push(self.holes(&t));
        }
        let args: Vec<Ty> = sig.generics.iter().map(|g| map[g].clone()).collect();
        let callee = Callee { sig: id, args, self_ty: st };
        let sig = if self.fine && self.defs[id].is_async && is_con(&sig.ret, "Future") {
            // Of which function it is a future.
            let of = std::iter::once(callee.self_ty.clone()).chain(callee.args.iter().cloned()).collect();
            Rc::new(Sig { ret: Ty::Con("Future".to_string(), vec![payload(&sig.ret)[0].clone(), Ty::Con(format!("@{}", id), of)]), ..(*sig).clone() })
        } else { sig };
        for g in sig.generics.iter().filter(|g| g.starts_with("impl#ret")) {
            // What the function returns is its own business. The caller has the bounds.
            let v = map[g].clone();
            let tag = format!("impl~{}{}", self.bind.len(), &g[8..]);
            // (`impl Deref<Target: Shape>` is about its Target as well.)
            let bounds: Vec<(String, Ty)> = bounds_in(&sig.bounds).iter().filter_map(|(of, b)| {
                let key = param_key(of)?;
                let rest = key.strip_prefix(g.as_str())?;
                if rest.is_empty() || rest.starts_with("::") { Some((format!("{}{}", tag, rest), subst(b, &map))) } else { None }
            }).collect();
            for (key, b) in bounds {
                let b = self.holes(&b);
                self.given.entry(key).or_insert_with(Vec::new).push(b);
            }
            self.env.insert(tag.clone(), v.clone());
            if let Ty::Var(n) = &v {
                self.opaque.insert(*n, tag.clone());
            }
            map.insert(g.clone(), Ty::Tag(tag, Box::new(v.clone())));
            self.pending.push(Pending::Reveal(callee.clone(), g.clone(), v));
        }
        let r = subst(&sig.ret, &map);
        let ret = self.holes(&r);
        Inst { params, ret, callee }
    }

    // What main or a test returns, also if all it says is `impl Termination`.
    pub fn returned(&mut self, id: usize) -> Ty {
        let sig = Rc::clone(&self.sigs[id]);
        match sig.generics.first() {
            Some(g) => {
                let c = Callee { sig: id, args: vec![con("_")], self_ty: unit() };
                self.reveal(&c, g).unwrap_or(sig.ret.clone())
            }
            None => sig.ret.clone(),
        }
    }

    // The type behind the `impl Trait` that `c` returns, once it is clear what `c` is: whatever comes
    // out of checking its body.
    pub(super) fn reveal(&mut self, c: &Callee, name: &str) -> Option<Ty> {
        let sig = Rc::clone(&self.sigs[c.sig]);
        let asked = c.sig;
        let mut c = Callee { sig: c.sig, args: c.args.iter().map(|a| self.resolved(a)).collect(), self_ty: self.resolved(&c.self_ty) };
        let is_open = |g: &String| g.starts_with("impl#ret");
        if has_var(&c.self_ty) || sig.generics.iter().zip(&c.args).any(|(g, a)| !is_open(g) && has_var(a)) {
            return None;
        }
        for (g, a) in sig.generics.iter().zip(c.args.iter_mut()) {
            if is_open(g) {
                *a = con("_");
            }
        }
        let c = self.close(&c);
        let sig = Rc::clone(&self.sigs[c.sig]);
        // An impl may say what the trait only calls an `impl Display`. Then it is what stands there in the impl's type.
        let place = sig.generics.iter().filter(|g| is_open(g)).position(|g| g == name);
        let named = asked != c.sig && !sig.generics.iter().any(|g| is_open(g));
        if !named && place.is_none() {
            return None;
        }
        let which = place.unwrap_or(0);
        let key = format!("{} {} {:?}", c.sig, show(&c.self_ty), c.args.iter().map(|a| show(a)).collect::<Vec<_>>());
        let promised = self.sigs[asked].ret.clone();
        let pick = |found: &Vec<Ty>| if named { opposite(&promised, &found[0], name) } else { found.get(which).cloned() };
        if let Some(found) = self.revealed.get(&key) {
            return pick(found);
        }
        if sig.in_trait && !self.defs[c.sig].body.is_some() {
            return None;
        }
        if self.reveals.contains(&key) {
            self.circles += 1;
            return None; // it calls itself: until all of it is read, the bounds have to do
        }
        if self.reveals.len() > 200 {
            die(self.defs[c.sig].line, &format!("to say what `{}` returns takes too many other functions that return an `impl Trait`", sig.name));
        }
        let circles = self.circles;
        self.revealing.push(c.sig);
        self.reveals.push(key.clone());
        let mut aside = Cx::default();
        self.trade(&mut aside);
        self.infer_fn(&c);
        if let Some(b) = &Rc::clone(&self.defs[c.sig]).body {
            self.note_closures(b);
        }
        let found: Vec<Ty> = if named {
            let ret = subst(&sig.ret, &self.env);
            vec![untag(&self.full_own(&ret))]
        } else {
            sig.generics.iter().filter(|g| is_open(g)).map(|g| untag(&self.full_own(&self.env[g]))).collect()
        };
        let ret = subst(&sig.ret, &self.env);
        let circular = self.circles > circles;
        // `fn two() -> impl Shape { Twice(one()) }`, asked while `one` is being read, which calls `two`: nobody can say before that is done.
        let is_open = |t: &Ty| has_inside(t, &|x| matches!(x, Ty::Var(v) if self.kinds[*v] == 'a' && !self.nevers.contains_key(v)));
        let ret = if circular { self.resolved(&ret) } else { ret };
        let too_soon = circular && is_open(&ret);
        // (`fn foo() -> impl Copy { foo }`: that what foo returns returns what foo returns can stay unsaid.)
        let is_lost = too_soon && is_open(&without_results(&ret));
        self.trade(&mut aside);
        self.revealing.pop();
        self.reveals.pop();
        if too_soon && !self.revealing.is_empty() {
            return None;
        }
        if is_lost {
            die(self.defs[c.sig].line, &format!("cannot tell what the `impl Trait` is that `{}` returns, which calls itself; add an annotation", sig.name));
        }
        if circular {
            self.circular.insert(c.sig);
        }
        let one = pick(&found);
        self.revealed.insert(key, found);
        one
    }

    // Puts away everything that is known about the function being checked, or gets it back.
    pub(super) fn trade(&mut self, other: &mut Cx) {
        if self.revealing.len() > 1 && self.revealing[..self.revealing.len() - 1].contains(&self.revealing[self.revealing.len() - 1]) || other.types.is_empty() {
            other.types = self.types.clone();
        } else {
            std::mem::swap(&mut self.types, &mut other.types);
        }
        std::mem::swap(&mut self.here, &mut other.here);
        std::mem::swap(&mut self.locals, &mut other.locals);
        std::mem::swap(&mut self.bind, &mut other.bind);
        std::mem::swap(&mut self.kinds, &mut other.kinds);
        std::mem::swap(&mut self.pending, &mut other.pending);
        std::mem::swap(&mut self.tries, &mut other.tries);
        std::mem::swap(&mut self.casts, &mut other.casts);
        std::mem::swap(&mut self.froms, &mut other.froms);
        std::mem::swap(&mut self.turned, &mut other.turned);
        std::mem::swap(&mut self.objects, &mut other.objects);
        std::mem::swap(&mut self.unsized_vars, &mut other.unsized_vars);
        std::mem::swap(&mut self.want, &mut other.want);
        std::mem::swap(&mut self.expect, &mut other.expect);
        std::mem::swap(&mut self.res, &mut other.res);
        std::mem::swap(&mut self.calls, &mut other.calls);
        std::mem::swap(&mut self.chains, &mut other.chains);
        std::mem::swap(&mut self.once, &mut other.once);
        std::mem::swap(&mut self.indexed, &mut other.indexed);
        std::mem::swap(&mut self.derefs, &mut other.derefs);
        std::mem::swap(&mut self.const_res, &mut other.const_res);
        std::mem::swap(&mut self.mut_inner, &mut other.mut_inner);
        std::mem::swap(&mut self.ref_binds, &mut other.ref_binds);
        std::mem::swap(&mut self.env, &mut other.env);
        std::mem::swap(&mut self.gats, &mut other.gats);
        std::mem::swap(&mut self.opaque, &mut other.opaque);
        std::mem::swap(&mut self.assumed, &mut other.assumed);
        std::mem::swap(&mut self.nevers, &mut other.nevers);
        std::mem::swap(&mut self.std_hashers, &mut other.std_hashers);
        std::mem::swap(&mut self.adopted, &mut other.adopted);
        self.forget_open();
        std::mem::swap(&mut self.given, &mut other.given);
        std::mem::swap(&mut self.fmt_bounds, &mut other.fmt_bounds);
        std::mem::swap(&mut self.rets, &mut other.rets);
        std::mem::swap(&mut self.loops, &mut other.loops);
        std::mem::swap(&mut self.passed, &mut other.passed);
        std::mem::swap(&mut self.in_lib, &mut other.in_lib);
        std::mem::swap(&mut self.scope_of, &mut other.scope_of);
        std::mem::swap(&mut self.trait_of, &mut other.trait_of);
        std::mem::swap(&mut self.strict, &mut other.strict);
        std::mem::swap(&mut self.looped, &mut other.looped);
        std::mem::swap(&mut self.done, &mut other.done);
        std::mem::swap(&mut self.meant, &mut other.meant);
        std::mem::swap(&mut self.through, &mut other.through);
        std::mem::swap(&mut self.behind_mut, &mut other.behind_mut);
        std::mem::swap(&mut self.behind_ref, &mut other.behind_ref);
        std::mem::swap(&mut self.slices, &mut other.slices);
        std::mem::swap(&mut self.renews, &mut other.renews);
        std::mem::swap(&mut self.const_tys, &mut other.const_tys);
        std::mem::swap(&mut self.unsized_tags, &mut other.unsized_tags);
        // And what a search for a method has noted, if it is in the middle of one.
        std::mem::swap(&mut self.dotted, &mut other.dotted);
        std::mem::swap(&mut self.std_first, &mut other.std_first);
        std::mem::swap(&mut self.vouched, &mut other.vouched);
        std::mem::swap(&mut self.hides, &mut other.hides);
        std::mem::swap(&mut self.only_of, &mut other.only_of);
    }

    pub(super) fn path(&mut self, e: &Expr, p: &Path) -> Ty {
        let want = self.want.take();
        let last = p.canon[p.canon.len() - 1].clone();
        if p.segs.len() == 1 {
            if let Some((t, at)) = self.local_at(&p.segs[0]) {
                self.meant.insert(e.id, at);
                if !self.nevers.is_empty() && matches!(self.bare(&t), Ty::Var(v) if self.nevers.get(v) == Some(&true)) {
                    return self.never(false); // the `e` of `Err(e) => e`
                }
                return t;
            }
            if self.env.get(&last).is_some_and(|t| con_name(t).starts_with('#')) {
                return self.const_tys.get(&last).cloned().unwrap_or(con("usize"));
            }
        }
        if p.owner.is_none() {
            if let Some(c) = self.value_ctor(&p.canon) {
                if p.canon.len() > 1 && !p.owner_gens.is_empty() {
                    let low = self.lower(&Ty::Con(p.canon[p.canon.len() - 2].clone(), p.owner_gens.clone()));
                    let t = self.holes(&low);
                    self.unify(&c.ty, &t);
                }
                self.apply_gens(&c.ty, &p.gens);
                if let (Shape::Unit, Some(w)) = (c.shape, &want) {
                    self.unify(w, &c.ty);
                }
                return match c.shape {
                    Shape::Tuple => {
                        let f = Ty::Fn(c.fields.iter().map(|f| f.ty.clone()).collect(), Box::new(c.ty.clone()));
                        if self.low { Ty::Con("fnitem".to_string(), vec![f, Ty::Con(format!("@={}", c.variant), vec![c.ty])]) } else { f }
                    }
                    _ => c.ty,
                };
            }
        }
        if p.canon.len() > 1 {
            let owner = self.owner_ty(p);
            if p.canon.len() > 2 && p.canon[0] == "f32" && p.canon[1] == "consts" {
                return con("f32");
            }
            // `<u8 as Limits>::MIN`, or `T::MIN` with a `T: Limits`, is not `u8::MIN`.
            let written = &p.canon[p.canon.len() - 2];
            if let Some(t) = self.assoc_const(&owner, written, &last) {
                let by_trait = p.owner.is_some() && self.has_const(written, &last)
                    || self.known_as(&owner).is_some_and(|tag| self.promises(&tag).iter().any(|b| self.has_const(&con_name(b), &last)));
                if !by_trait {
                    return t;
                }
            }
            if let Some(t) = self.assoc_value(e, p, &owner, &last) {
                return t;
            }
            // `Zero::ZERO`, of whichever type is wanted here.
            if let (None, Some(w)) = (&p.owner, want.as_ref().filter(|w| self.known(w) && self.has_const(written, &last))) {
                let of = Path { owner: Some(w.clone()), canon: vec![written.clone(), last.clone()], ..p.clone() };
                if let Some(t) = self.assoc_value(e, &of, w, &last) {
                    return t;
                }
            }
        }
        // A constant of the program's own goes by one name: `Duration::LIMIT` is no `const LIMIT`.
        let another = p.canon.len() > 1 && self.names.values.contains(&last) && !is_lib(&last);
        if let Some(t) = self.consts.get(&last).filter(|_| !another) {
            return t.clone();
        }
        let expected = match &want {
            Some(w) => self.shallow(w),
            None => unit(),
        };
        let first = match &expected {
            Ty::Fn(ps, _) => ps.clone(),
            _ => Vec::new(),
        };
        if let (Some(_), true) = (&p.owner, by_name(p, "IntoIterator", "into_iter") && !self.own_trait(&p.canon[0])) {
            let on = self.owner_ty(p);
            if let Some(t) = first.first() {
                self.unify(t, &on);
            }
            let x = self.spelled_out(e, 1, true);
            let ret = self.fresh();
            let t = self.closure_of_path(&x, &Ty::Fn(vec![on], Box::new(ret)));
            return if self.low { con1("fnitem", t) } else { t };
        }
        let i = self.resolve_fn(p, e.line, &first);
        self.calls.insert(e.id, i.callee.clone());
        let lends = lends_as(p) && !self.own_trait(&p.canon[0]) && (p.owner.is_none() || !self.sigs[i.callee.sig].user);
        let as_call = lends || !self.sigs[i.callee.sig].user && (AS_METHODS.contains(&last.as_str()) || last == "try_from" || ["into_iter", "to_owned", "type_id"].contains(&last.as_str()) || last == "from_iter" && !first.is_empty() || self.lends_places(i.callee.sig));
        let mut ps = i.params;
        let kind = self.sigs[i.callee.sig].self_kind;
        match kind {
            SelfKind::Static => {}
            SelfKind::Value => ps.insert(0, i.callee.self_ty.clone()),
            SelfKind::Shared => ps.insert(0, ref_to(i.callee.self_ty.clone())),
            SelfKind::Mut => ps.insert(0, mut_to(i.callee.self_ty.clone())),
        }
        if let (true, Ty::Fn(given, _)) = (as_call, &expected) {
            if kind != SelfKind::Static && (is_con(&ps[0], &p.canon[p.canon.len() - 2]) || by_name(p, "IntoIterator", "into_iter") || p.owner.is_none() && (by_name(p, "ToOwned", "to_owned") || by_name(p, "Any", "type_id"))) && !given.is_empty() {
                ps[0] = given[0].clone(); // `TryInto::try_into`: of whatever type it is given
            }
            if last == "from_iter" {
                ps[0] = given[0].clone(); // of anything that has the items
            }
            for (a, b) in given.iter().zip(&ps) {
                self.unify(a, b);
            }
        }
        let iterates = by_name(p, "IntoIterator", "into_iter") || p.canon.len() == 2 && p.canon[0] == "Iterator" && !self.own_trait("Iterator");
        if (as_call || iterates) && p.owner.is_none() && kind != SelfKind::Static {
            let on = strip(&self.shallow(&ps[0]));
            let given = matches!(&expected, Ty::Fn(given, _) if !given.is_empty());
            let nobodys = !given && iterates || p.canon.len() == 2 && is_con(&on, &p.canon[0]) && (lends || !crate::parser::std_trait_of(&last).is_empty());
            if nobodys {
                let on = self.fresh();
                ps[0] = match kind {
                    SelfKind::Shared => ref_to(on),
                    SelfKind::Mut => mut_to(on),
                    _ => on,
                };
            }
            let gives = match &expected {
                Ty::Fn(_, r) => (**r).clone(),
                _ => self.fresh(),
            };
            let open = lends && p.owner_gens.is_empty() && !self.known(&strip(&self.shallow(&gives)));
            if nobodys || open || matches!(on, Ty::Var(_)) && !self.known(&on) {
                let x = self.spelled_out(e, ps.len(), true);
                let t = Ty::Fn(ps, Box::new(gives));
                self.pending.push(Pending::Spelled(x, t.clone(), lends));
                return if self.low { con1("fnitem", t) } else { t };
            }
        }
        if as_call && (kind == SelfKind::Static || self.known(&strip(&self.shallow(&ps[0])))) {
            // `.map(str::parse)` is `.map(|s| str::parse(s))`.
            let x = self.spelled_out(e, ps.len(), kind != SelfKind::Static);
            let ret = self.fresh();
            if let (true, Ty::Fn(_, r)) = (lends, &expected) {
                self.unify(&ret, r);
            }
            if let Some(to) = if lends { self.lent_to(p) } else { None } {
                self.unify(&ret, &to);
            }
            let t = self.closure_of_path(&x, &Ty::Fn(ps, Box::new(ret)));
            return if self.low { con1("fnitem", t) } else { t };
        }
        if ps.len() == 1 && self.sigs[i.callee.sig].name == "into" && !self.sigs[i.callee.sig].user {
            if let Some(to) = p.owner_gens.first() {
                let to = self.lower(to); // `Into::<String>::into`
                let to = self.holes(&to);
                self.unify(&i.ret, &to);
            }
            self.into_it(&ps[0], &i.ret);
        }
        if ps.len() == 1 && kind == SelfKind::Static && !self.sigs[i.callee.sig].user {
            if self.sigs[i.callee.sig].name == "from" {
                self.pending.push(Pending::Into(ps[0].clone(), i.ret.clone())); // `.map(VecDeque::from)`
            }
        }
        let f = Ty::Fn(ps, Box::new(i.ret));
        if !self.low {
            return f;
        }
        // Which function it is belongs to the type.
        let mut of = vec![i.callee.self_ty];
        of.extend(i.callee.args);
        let mut item = vec![f, Ty::Con(format!("@{}", i.callee.sig), of)];
        if let (true, Some(owner), false) = (self.fine && p.canon.len() == 2, &p.owner, self.sigs[i.callee.sig].user) {
            // `<Shape as Debug>::fmt`: std.rsi has that somewhere else, and only what was written says how to call it.
            let owner = self.lower(owner);
            let given = p.owner_gens.iter().map(|t| self.lower(t)).collect();
            item.push(Ty::Con("as~".to_string(), vec![self.holes(&owner), Ty::Con(p.canon[0].clone(), given), con(&p.canon[1])]));
        }
        Ty::Con("fnitem".to_string(), item)
    }

    pub(super) fn closure_of_path(&mut self, x: &Rc<Expr>, want: &Ty) -> Ty {
        let ExprKind::Closure(params, body, _) = &x.kind else { return unit() };
        let want = self.resolved(want);
        let t = self.closure(params, body, &want);
        self.types[x.id] = t.clone();
        t
    }

    // The function `e` as a closure that calls it.
    pub(super) fn spelled_out(&mut self, e: &Expr, count: usize, method: bool) -> Rc<Expr> {
        if let Some(x) = self.spelled.get(&e.id) {
            return Rc::clone(x);
        }
        let mut mk = |kind: ExprKind| {
            self.types.push(unit());
            let id = self.types.len() - 1;
            self.editions.insert(id, 2024); // `IntoIterator::into_iter` never was what `x.into_iter()` used to be
            Expr { id, line: e.line, kind }
        };
        let mut params = Vec::new();
        let mut args = Vec::new();
        for i in 1..=count {
            let name = format!("a{}", i);
            let one = vec![name.clone()];
            args.push(mk(ExprKind::Path(Path { segs: one.clone(), canon: one, gens: Vec::new(), owner_gens: Vec::new(), owner: None })));
            let id = args[i - 1].id;
            params.push(ParamDef { pat: Pat { id, line: e.line, kind: PatKind::Bind(name, false, RefKind::Move, None) }, ty: None });
        }
        let body = match &e.kind {
            ExprKind::Path(p) if method => {
                let name = &p.canon[p.canon.len() - 1];
                let call = mk(ExprKind::Method(Box::new(args.remove(0)), name.clone(), p.gens.clone(), args));
                let of = crate::parser::std_trait_of(name);
                if !of.is_empty() && p.canon[p.canon.len() - 2] == of {
                    self.of_std.insert(call.id, of);
                }
                call
            }
            _ => {
                let f = mk(e.kind.clone());
                mk(ExprKind::Call(Box::new(f), args))
            }
        };
        let x = Rc::new(mk(ExprKind::Closure(params, Box::new(body), false)));
        self.spelled.insert(e.id, Rc::clone(&x));
        if self.fine {
            self.not_written.insert(x.id);
        }
        x
    }

    // `Box::new(x)`, `Box::<dyn Error>::from(x)`
    // What `Box::new` or `Box::pin` makes of that.
    pub(super) fn boxed_ty(&mut self, f: &Expr, inside: Ty) -> Ty {
        let ExprKind::Path(p) = &f.kind else { return con1("Box", inside) };
        let t = match p.owner_gens.first() {
            Some(t) => {
                let low = self.lower(t);
                con1("Box", self.holes(&low))
            }
            None => con1("Box", inside),
        };
        if p.segs[p.segs.len() - 1] == "pin" { con1("Pin", t) } else { t }
    }

    // `None::<String>`, `Ok::<_, E>(x)`.
    pub(super) fn apply_gens(&mut self, t: &Ty, gens: &Vec<Ty>) {
        if let Ty::Con(_, args) = t {
            for (a, g) in args.iter().zip(gens) {
                let low = self.lower(g);
                let g = self.holes(&low);
                self.unify(a, &g);
            }
        }
    }

    pub(super) fn owner_ty(&mut self, p: &Path) -> Ty {
        if let Some(t) = &p.owner {
            if *t == Ty::Param("!".to_string()) && self.enums.contains_key(NEVER) {
                return con(NEVER);
            }
            let low = self.lower(t);
            return self.holes(&low);
        }
        let name = p.canon[p.canon.len() - 2].clone();
        let name = match name.as_str() {
            "ScopedJoinHandle" => "JoinHandle".to_string(),
            "Weak" if p.canon.contains(&"sync".to_string()) => "ArcWeak".to_string(),
            _ => name,
        };
        let low = self.lower(&if p.owner_gens.is_empty() { self.wide(&name) } else { Ty::Con(name.clone(), p.owner_gens.clone()) });
        let t = self.holes(&low);
        if let Ty::Con(n, args) = &t {
            if args.is_empty() {
                let k = self.arity(n);
                let mut vars = Vec::new();
                for _ in 0..k {
                    vars.push(self.fresh());
                }
                return Ty::Con(n.clone(), vars);
            }
        }
        t
    }

    // Is there a trait of the program's called this that has such a constant?
    pub fn has_const(&self, trait_name: &str, name: &str) -> bool {
        self.traits.get(trait_name).is_some_and(|d| d.consts.iter().any(|c| c.name == name))
    }

    pub fn assoc_const(&self, owner: &Ty, written: &str, name: &str) -> Option<Ty> {
        let real = con_name(&self.shallow(owner));
        if is_int(&real) && ["MAX", "MIN", "BITS"].contains(&name) {
            return Some(if name == "BITS" { con("u32") } else { owner.clone() });
        }
        if written == "consts" && ["OS", "ARCH", "FAMILY"].contains(&name) {
            return Some(ref_to(con("str")));
        }
        if is_float(&real) || written == "consts" {
            if !float_limit(false, name).is_empty() {
                return Some(con(if name.ends_with("_EXP") { "i32" } else { "u32" }));
            }
            if !float_const(false, name).is_empty() {
                return Some(if real == "f32" { con("f32") } else { con("f64") });
            }
        }
        if real == "char" && name == "UNICODE_VERSION" {
            return Some(tuple(vec![con("u8"), con("u8"), con("u8")]));
        }
        if real == "char" && name.starts_with("MAX_LEN") {
            return Some(con("usize"));
        }
        if real == "char" && ["MAX", "MIN", "REPLACEMENT_CHARACTER"].contains(&name) {
            return Some(con("char"));
        }
        None
    }

    // The type of an associated constant, and where the code generator will find it.
    pub(super) fn assoc_value(&mut self, e: &Expr, p: &Path, owner: &Ty, name: &str) -> Option<Ty> {
        let of = match (&p.owner, self.tag_of(owner)) {
            (Some(_), _) if p.canon[0] != "<>" => Some(Ty::Con(p.canon[0].clone(), p.owner_gens.iter().map(|t| self.lower(t)).collect())),
            (_, Some(tag)) => self.promises(&tag).into_iter().find(|b| match b {
                Ty::Con(tr, _) => self.consts.contains_key(&format!("{}::{}", tr, name)),
                _ => false,
            }),
            _ => None,
        };
        let plain = self.own(owner);
        let at = self.const_at(&plain, name, of.as_ref(), e.id)?;
        if !at.in_trait && has_var(&self.resolved(&plain)) && !has_param(&at.self_ty) {
            self.unify(&plain, &at.self_ty); // `Format::PLAIN`, of the one `impl Format<3>` that has it
        }
        let t = self.consts[&at.key].clone();
        // Its type may mention its owner's parameters.
        let t = self.renormalize(&subst(&t, &self.const_env(&at, &plain)));
        self.const_res.insert(e.id, (at, plain));
        Some(t)
    }

    pub fn const_env(&self, at: &ConstAt, owner: &Ty) -> HashMap<String, Ty> {
        let mut map = HashMap::new();
        if !at.in_trait {
            self.matches(&at.self_ty, owner, &mut map);
            at.trait_args.iter().zip(&at.asked).for_each(|(a, is)| {
                self.matches(a, is, &mut map);
            });
            if at.bounds.iter().any(|g| !map.contains_key(&g.name)) {
                self.settle_map(&at.bounds, &mut map); // `impl<F: Fn() -> T, T> Route for F`
            }
        } else {
            map.extend(at.bounds.iter().map(|g| g.name.clone()).zip(at.trait_args.iter().cloned()));
        }
        map.insert("Self".to_string(), owner.clone());
        map
    }

    // Where an associated constant lives. `of`: the trait it was asked for by. If that was none, those count that are in scope where
    // the path is, which is expression `id`.
    pub fn const_at(&self, owner: &Ty, name: &str, of: Option<&Ty>, id: usize) -> Option<ConstAt> {
        let list = self.const_list.get(name)?;
        let traits = |c: &&ConstAt| !c.trait_name.is_empty();
        if let (None, Some(first), Some(home)) = (of, list.iter().find(traits), self.trait_blocks.get(&id)) {
            if list.iter().filter(traits).any(|c| c.trait_name != first.trait_name) {
                let seen = self.traits_within(Within { home: *home, from: 0, to: 0 });
                let near: Vec<ConstAt> = list.iter().filter(|c| c.trait_name.is_empty() || seen.contains(&c.trait_name)).cloned().collect();
                if let Some(found) = self.const_in(&near, owner, None) {
                    return Some(found);
                }
            }
        }
        self.const_in(list, owner, of)
    }

    fn const_in(&self, list: &Vec<ConstAt>, owner: &Ty, of: Option<&Ty>) -> Option<ConstAt> {
        let (tr, args) = match of {
            Some(Ty::Con(n, a)) => (n.clone(), a.clone()),
            _ => (String::new(), Vec::new()),
        };
        let mut best: Option<&ConstAt> = None;
        let wanted: Vec<Ty> = args.iter().map(|a| self.resolved(a)).collect();
        let roughly = |b: &ConstAt| other_list(&b.self_ty, &self.resolved(owner)) || b.trait_args.iter().zip(&wanted).any(|(h, w)| other_list(h, w));
        for c in list {
            if !tr.is_empty() && c.trait_name != tr {
                continue;
            }
            if c.in_trait {
                if best.is_none() && self.fits(owner, &c.trait_name, &args) {
                    best = Some(c);
                }
                continue;
            }
            let mut map = HashMap::new();
            if self.matches(&c.self_ty, owner, &mut map) && self.args_fit(&c.trait_name, &c.trait_args, &args, owner, &mut map) && self.bounds_hold(&c.bounds, &map) {
                if c.trait_name.is_empty() {
                    return Some(c.clone());
                }
                if best.map(|b| b.in_trait || roughly(b)).unwrap_or(true) {
                    best = Some(c);
                }
            }
        }
        let mut best = best.cloned()?;
        let more = |g: &Generic| !within(&best.self_ty, &g.name) && best.trait_args.iter().any(|a| within(a, &g.name));
        if !best.in_trait && !args.is_empty() && best.bounds.iter().any(more) {
            let mut map = HashMap::new();
            self.matches(&best.self_ty, owner, &mut map);
            self.args_fit(&best.trait_name, &best.trait_args, &args, owner, &mut map);
            best.asked = best.trait_args.iter().map(|a| subst(a, &map)).collect();
        }
        if best.in_trait && !best.bounds.is_empty() {
            // What the trait's own parameters are, the impl says.
            for i in self.impls.get(&best.trait_name).unwrap_or(&Vec::new()) {
                let mut map = HashMap::new();
                if self.matches(&i.self_ty, owner, &mut map) && self.args_fit(&best.trait_name, &i.args, &args, owner, &mut map) && self.bounds_hold(&i.bounds, &map) {
                    let have = i.args.iter().map(|a| subst(a, &map)).collect();
                    best.trait_args = self.trait_args(&best.trait_name, &have, owner);
                    break;
                }
            }
        }
        Some(best)
    }

    // `Wake::wake(x)`, declared as `fn wake(self: Arc<Self>)`: what x is an Arc of.
    pub(super) fn held_in(&self, trait_name: &str, method: &str, arg: &Ty) -> Option<Ty> {
        let ids = self.in_trait(trait_name, method);
        let recv = ids.iter().filter(|i| self.sigs[**i].in_trait).find_map(|i| self.sigs[*i].recv.clone())?;
        let mut map = HashMap::new();
        let found = !matches!(unmark(&recv).unwrap_or(recv.clone()), Ty::Param(_)) && self.matches(&recv, &self.own(arg), &mut map);
        map.remove("Self").filter(|t| found && self.known(t))
    }

    // What a trait itself says about `cancel(&mut self, c: C)` does not tell what C has to do with the type it is
    // called on. `impl<C> Karp<C> for Sparse<C>` does.
    pub(super) fn relate(&mut self, c: &Callee) {
        let sig = &self.sigs[c.sig];
        if sig.in_trait && sig.user && sig.n_impl > 0 && c.args.len() >= sig.n_impl {
            let bound = Ty::Con(sig.trait_name.clone(), c.args[..sig.n_impl].to_vec());
            if has_var(&self.resolved(&bound)) || has_var(&self.resolved(&c.self_ty)) {
                self.pending.push(Pending::Bound(c.self_ty.clone(), bound));
            }
        }
    }

    // `Into::into(x)` with `T: Into<[Span; 1]>`: the bounds of the parameter say what the path leaves open.
    pub(super) fn as_bounded(&mut self, t: &Ty, trait_name: &str, want: &Vec<Ty>, name: &str, gens: &Vec<Ty>) -> Option<Inst> {
        let tag = self.known_as(t).filter(|_| want.iter().all(|a| is_con(a, "_")))?;
        let bounds: Vec<Ty> = self.promises(&tag).into_iter().filter(|b| con_name(b) == trait_name).collect();
        let [Ty::Con(_, args)] = bounds.as_slice() else { return None };
        let id = self.select(t, trait_name, args, name)?;
        let own = self.own(t);
        let i = self.inst(id, Some(own.clone()), gens);
        let i = self.as_declared(i, &own, trait_name, name, gens);
        self.settle_bound(&i.callee, &bounds[0]);
        Some(i)
    }

    // An impl may write `()` where its trait says `Self::Output<T>`. Whoever only knows the bound has the T.
    pub(super) fn as_declared(&mut self, i: Inst, t: &Ty, tr: &str, name: &str, gens: &Vec<Ty>) -> Inst {
        let declared = match self.under(tr, name).first() {
            Some(id) if *id != i.callee.sig && self.sigs[*id].in_trait && (mentions_gat(&self.sigs[*id].ret) || self.sigs[*id].params.iter().any(|p| mentions_gat(p))) => *id,
            _ => return i,
        };
        let d = self.inst(declared, Some(t.clone()), gens);
        for (a, b) in i.params.iter().zip(&d.params) {
            self.unify(a, b);
        }
        self.unify(&i.ret, &d.ret);
        Inst { params: d.params, ret: d.ret, callee: i.callee }
    }

    pub(super) fn resolve_fn(&mut self, p: &Path, line: usize, args: &Vec<Ty>) -> Inst {
        let i = self.resolve_path(p, line, args);
        self.hides.borrow_mut().clear();
        self.only_named.borrow_mut().clear();
        i
    }

    fn resolve_path(&mut self, p: &Path, line: usize, args: &Vec<Ty>) -> Inst {
        let last = p.canon[p.canon.len() - 1].clone();
        if p.canon.len() > 1 {
            let ty = self.owner_ty(p);
            let named = &p.canon[p.canon.len() - 2];
            if p.owner.is_some() && named != "<>" {
                self.only_named.replace(named.clone());
            }
            if self.is_only_bounds(&ty) {
                self.hides.replace(con_name(&strip(&self.shallow(&ty)))); // `T::from(1)` is not what the type has itself
            }
            if let (true, Some(w)) = (last == "default" && args.is_empty(), self.wanted.clone()) {
                // `take(Box::default())`: which Box is asked for tells the impls apart.
                let same = matches!((self.raw(&ty), self.raw(&w)), (Ty::Con(n, _), Ty::Con(m, _)) if n == m);
                if same && is_own(&self.raw(&ty)) {
                    self.unify(&ty, &w);
                }
            }
            if let ("from", [x], true) = (last.as_str(), &args[..], p.canon[p.canon.len() - 2] == "Pin") {
                // `Pin::from(boxed)`: to Ruby, the same Box.
                let id = self.under("Any", "itself")[0];
                let mut i = self.inst(id, Some(x.clone()), &Vec::new());
                i.ret = con1("Pin", i.ret);
                return i;
            }
            if last == "default" && args.is_empty() && is_own(&self.raw(&ty)) && (has_var(&self.resolved(&ty)) || self.is_boxed_t(&ty)) {
                // `map.get_or_insert_with(Box::default)`: whose Default that is shows later, as with `Default::default`.
                let id = self.under("Any", "default")[0];
                return self.inst(id, Some(ty), &Vec::new());
            }
            if last == "from" && args.len() == 1 && self.is_itself(&ty, &args[0]) {
                let id = self.under("Any", "itself")[0];
                return self.inst(id, Some(ty), &p.gens);
            }
            let real = con_name(&ty);
            let named = p.canon[p.canon.len() - 2].clone();
            if named == "Ord" {
                let of = if p.owner.is_some() { Some(ty.clone()) } else { args.first().cloned() }.map(|t| self.own(&self.resolved(&t)));
                if let Some(t) = of.filter(|t| self.orders_by_lt(t, &last)) {
                    return self.inst(self.under("Any", &last)[0], Some(t), &p.gens);
                }
            }
            if real == "Lazy" && last == "default" {
                let id = self.under("Any", "default")[0];
                let i = self.inst(id, Some(ty.clone()), &Vec::new());
                return Inst { ret: ty, ..i }; // with the mark that says which of the two it is
            }
            if let (true, Some(id)) = (real == "Lazy" && named.starts_with("Lazy"), self.under(&named, &last).first().copied().filter(|_| last == "new")) {
                // `LazyCell::<String>::new(..)`
                let i = self.inst(id, None, &p.gens);
                self.unify(&i.ret, &ty);
                return i;
            }
            if let (true, Some(tag)) = (named == "<>" || p.owner.is_none(), self.known_as(&ty)) {
                let plain = self.own(&ty);
                if let Some((id, bound)) = self.promised(&tag, &plain, &last) {
                    // `T::from(1u8)`, `T::put(&x, 1u8)`
                    let at = usize::from(self.sigs[id].self_kind != SelfKind::Static);
                    let (id, bound) = self.told_twice(&tag, &plain, &bound, &last, args.get(at)).unwrap_or((id, Some(bound)));
                    let i = self.inst(id, Some(plain.clone()), &p.gens);
                    let i = match &bound {
                        Some(b) => self.as_declared(i, &plain, &con_name(b), &last, &p.gens),
                        None => i,
                    };
                    if let Some(bound) = &bound {
                        self.settle_bound(&i.callee, bound);
                    }
                    return i;
                }
            }
            if let (Some(_), false) = (&p.owner, named == "<>") {
                let targs: Vec<Ty> = p.owner_gens.iter().map(|t| self.lower(t)).collect();
                if self.known(&ty) {
                    if let ("clone_from", Some(whose)) = (last.as_str(), self.cloned_by(&last, Some(&ty), args)) {
                        return self.inst(self.under("Any", &last)[0], Some(whose), &p.gens);
                    }
                    if let Some(i) = self.as_bounded(&ty, &named, &targs, &last, &p.gens) {
                        return i;
                    }
                    // `<i128 as From<_>>::from(x)` with an i64: x decides, and std has more of them than are written down.
                    let open = !targs.is_empty() && targs.iter().all(|a| is_con(a, "_") || matches!(self.shallow(a), Ty::Var(_)));
                    if open && !args.is_empty() {
                        let mut ids = self.lookup_all(&ty, &last);
                        ids.extend(self.prelude(if is_int(&real) { "Int" } else if is_float(&real) { "Float" } else { &real }, &last));
                        ids.retain(|i| !self.sigs[*i].user || self.sigs[*i].trait_name == named && !self.sigs[*i].in_trait);
                        let from = ids.first().map_or(0, |i| usize::from(self.sigs[*i].self_kind != SelfKind::Static)).min(args.len());
                        if let Some(decl) = ids.first().and_then(|id| self.beside_default(&ty, *id)) {
                            return self.inst(decl, Some(ty), &p.gens);
                        }
                        if ids.iter().any(|i| !self.sigs[*i].user) || ids.len() > 1 && args.len() > from {
                            let id = self.pick(&ty, &ids, &args[from..].to_vec(), line);
                            return self.inst(id, Some(ty), &p.gens);
                        }
                    }
                    if let Some(id) = self.select(&ty, &named, &targs, &last) {
                        let own = self.own(&ty);
                        let i = self.inst(id, Some(own.clone()), &p.gens);
                        let i = self.as_declared(i, &own, &named, &last, &p.gens);
                        self.settle_bound(&i.callee, &Ty::Con(named, targs));
                        return i;
                    }
                }
            }
            if let (None, Some(a), false) = (&p.owner, args.first(), self.traits.contains_key(&named)) {
                if let Some(whose) = if named == "Clone" { self.cloned_by(&last, None, args) } else { None } {
                    // That a `&Rc<T>` is copied, and not the Rc, only the type says.
                    return self.inst(self.under("Any", &last)[0], Some(whose), &p.gens);
                }
                // `BorrowMut::<[u32]>::borrow_mut(&mut x)`: one of std's traits, on a type of ours.
                let t = strip(&self.tagged(a));
                let targs: Vec<Ty> = p.owner_gens.iter().map(|t| self.lower(t)).collect();
                if self.impls.contains_key(&named) && self.known(&t) {
                    let mut ids = if targs.is_empty() && args.len() > 1 { self.lookup_all(&t, &last) } else { Vec::new() };
                    ids.retain(|i| self.sigs[*i].user && self.sigs[*i].trait_name == named && !self.sigs[*i].in_trait);
                    // `Mul::mul(v, 2.0)` and `Mul::mul(v, w)`: what follows says which.
                    let id = if ids.len() > 1 { Some(self.pick(&t, &ids, &args[1..].to_vec(), line)) } else { self.select(&t, &named, &targs, &last) };
                    if let Some(id) = id.filter(|id| !self.stays_outside(&[a.clone()], *id, &last)) {
                        let i = self.inst(id, Some(self.shallow(&t)), &p.gens);
                        self.settle_bound(&i.callee, &Ty::Con(named, targs));
                        return i;
                    }
                }
            }
            if self.traits.contains_key(&named) {
                // Trait::method(x) or <T as Trait>::method: that trait's version and no other.
                let t = match (&p.owner, args.first()) {
                    (Some(_), _) => Some(ty.clone()),
                    // `Num::from_int(1)`, `Error::invalid_length(3, &self)`: the argument says nothing about whose from_int that is.
                    (None, Some(_)) if !self.in_trait(&named, &last).iter().any(|i| self.sigs[*i].self_kind != SelfKind::Static || self.sigs[*i].params.first().is_some_and(|t| names_self(t) || *t == Ty::Param("Self".to_string()))) => None,
                    (None, Some(a)) if self.held_in(&named, &last, a).is_some() => self.held_in(&named, &last, a),
                    (None, Some(a)) => {
                        // `Buf::chain(x, y)` takes a `&[u8]` as it is, if that has the trait.
                        let by_value = self.in_trait(&named, &last).iter().any(|i| self.sigs[*i].self_kind == SelfKind::Value);
                        let a = match self.own(a) {
                            Ty::Con(n, x) if n == "Pin" && !by_value => x[0].clone(), // `self: Pin<&mut Self>`
                            _ => a.clone(),
                        };
                        let whole = match self.own(&a) {
                            Ty::Ref(x) | Ty::RefMut(x) if !by_value => self.own(&x),
                            t => t,
                        };
                        let plain = is_borrow(&whole) && self.known(&whole) && self.lookup_all(&whole, &last).iter().any(|i| self.sigs[*i].trait_name == named);
                        Some(if plain { whole } else { self.unborrowed_tagged(&a) })
                    }
                    _ => None,
                };
                if let Some(t) = t {
                    let ids: Vec<usize> = self.lookup_all(&t, &last).into_iter().filter(|i| self.sigs[*i].trait_name == named).collect();
                    // `<[u8] as PartialOrd<[u8]>>::partial_cmp` says which; otherwise the arguments do.
                    let want: Vec<Ty> = p.owner_gens.iter().map(|t| self.lower(t)).collect();
                    if let Some(i) = self.as_bounded(&t, &named, &want, &last, &p.gens) {
                        return i;
                    }
                    let told = ids.iter().find(|i| self.args_fit(&named, &self.sigs[**i].trait_args, &want, &t, &mut HashMap::new())).copied();
                    let from = ids.first().map(|i| (self.sigs[*i].self_kind != SelfKind::Static) as usize).unwrap_or(0).min(args.len());
                    let id = match told {
                        _ if ids.is_empty() => None,
                        Some(id) if !want.is_empty() => Some(id),
                        None => Some(self.std_way(&t, &ids).unwrap_or(ids[0])),
                        _ => Some(self.pick(&t, &ids, &args[from..].to_vec(), 0)),
                    };
                    if let Some(id) = id {
                        let decl = self.of_number(&t, id);
                        let i = self.inst(decl.unwrap_or(id), Some(t), &p.gens);
                        if decl.is_some() {
                            self.ask_number(&i.callee);
                        }
                        if !want.is_empty() {
                            // `IntoDeserializer::<Error>::into_deserializer("x")`
                            self.settle_bound(&i.callee, &Ty::Con(named, want));
                        }
                        return i;
                    }
                }
            }
            if last == "fmt" && FMT_TRAITS.contains(&named.as_str()) && !self.is_user(&named) {
                let t = match (&p.owner, args.first()) {
                    (None, Some(a)) => strip(&self.shallow(a)),
                    (None, None) => self.fresh(),
                    _ => strip(&ty),
                };
                let through = match args.first().map(|a| self.shallow(a)) {
                    Some(Ty::Ref(x)) => is_borrow(&self.shallow(&x)),
                    _ => false,
                };
                let id = self.under("Any", &if named == "Pointer" && through { "fmt_Address".to_string() } else { format!("fmt_{}", named) })[0];
                return self.inst(id, Some(t), &p.gens);
            }
            // `impl Default for Box<Mine>` is not every Box's.
            let under = |cx: &Self, key: &str| -> Vec<usize> {
                let its = |i: &usize| !cx.sigs[*i].user || !is_own(&cx.sigs[*i].self_ty) || cx.matches(&cx.sigs[*i].self_ty, &ty, &mut HashMap::new());
                cx.under(key, &last).into_iter().filter(its).collect()
            };
            let mut ids = if named == "Box" && self.low { self.prelude("Box", &last) } else { Vec::new() };
            if ids.is_empty() {
                ids = self.lookup(&ty, &last);
            }
            if (p.owner.is_none() || named == "<>") && ids.first().is_some_and(|i| self.sigs[*i].user) && !self.is_user(&real) {
                // `Arc::from_raw(p)` is Arc's own, even next to an `impl Link for Arc<Io>` that has a `from_raw`.
                let its = self.std_own(&ty, &last);
                ids = if its.is_empty() { ids } else { its };
            }
            if ids.is_empty() {
                ids = under(self, &real);
            }
            // `<A as Clone>::clone` is not what another trait has by that name, nor is `T::clone` one that nobody promised.
            if p.owner.is_some() && named != "<>" && !self.is_user(&named) {
                ids.retain(|i| !self.sigs[*i].user || self.sigs[*i].trait_name == named);
            } else if !ids.is_empty() && self.is_only_bounds(&ty) {
                // (`impl<C: Config> Private for C {}` is there for every such C, and needs no promise.)
                ids.retain(|i| !self.sigs[*i].user || !self.own_trait(&self.sigs[*i].trait_name) && !self.sigs[*i].trait_name.is_empty() || self.is_for_all(*i));
            }
            if ids.is_empty() && !self.is_user(&named) {
                ids = under(self, &named); // `LazyLock::<u8>::new`, which makes a `Lazy`
            }
            if let (true, "from", [x], [into, ..]) = (ids.is_empty() && is_own(&self.raw(&ty)), last.as_str(), &args[..], &self.prelude("Any", "into")[..]) {
                // `BoxError::from(x)`, by an alias, is `x.into()` as the parser has it for `Box::from(x)`.
                let i = self.inst(*into, Some(x.clone()), &Vec::new());
                self.unify(&i.ret, &ty);
                return i;
            }
            let mut ty = ty;
            if let (true, None, Some(a)) = (ids.is_empty() && named == "RangeBounds", &p.owner, args.first()) {
                // `RangeBounds::contains(&r, &x)`: ranges have it without that being written down as a trait's.
                let t = strip(&self.full(a));
                ids = self.lookup(&t, &last).into_iter().filter(|i| !self.sigs[*i].user).collect();
                ty = if ids.is_empty() { ty } else { t };
            }
            // `usize::max(a, b)` is not a `fn max() -> Self` that some trait has for usize.
            let takes = |i: &usize| self.sigs[*i].params.len() + if self.sigs[*i].self_kind == SelfKind::Static { 0 } else { 1 };
            if let (Some(given), true) = (self.passed, !ids.is_empty() && !self.is_user(&real) && ids.iter().all(|i| self.sigs[*i].user) && !self.traits.contains_key(&real)) {
                ids.retain(|i| takes(i) == given);
                if ids.is_empty() {
                    ids = self.prelude("Any", &last);
                }
            }
            if real == "Any" && last == "type_id" && p.owner.is_none() {
                // (`Any` is what the prelude calls any type, too.)
                let whose = args.first().map(|a| match self.shallow(a) {
                    Ty::Ref(x) => self.tagged(&x), // a `&str` in a `&&str`
                    _ => self.unborrowed_tagged(a),
                });
                return self.inst(self.under("Any", &last)[0], whose, &p.gens);
            }
            if let Some(whose) = self.cloned_by(&last, if real == "Clone" && p.owner.is_none() { None } else { Some(&ty) }, args) {
                return self.inst(self.under("Any", &last)[0], Some(whose), &p.gens);
            }
            if !ids.is_empty() {
                // `Type::method(x, arg)`: only what follows the receiver tells impls apart.
                let from = if self.sigs[ids[0]].self_kind == SelfKind::Static { 0 } else { 1.min(args.len()) };
                let want: Vec<Ty> = p.owner_gens.iter().map(|t| self.lower(t)).collect();
                let told = p.owner.is_some() && want.iter().any(|a| !is_con(a, "_") && !matches!(self.shallow(a), Ty::Var(_))) && self.std_way(&ty, &ids).is_some();
                let id = if told {
                    let fits = ids.iter().find(|i| self.args_fit(&named, &self.sigs[**i].trait_args, &want, &ty, &mut HashMap::new())).copied();
                    fits.or(self.std_way(&ty, &ids)).unwrap()
                } else {
                    self.pick(&ty, &ids, &args[from..].to_vec(), line)
                };
                let id = self.beside_default(&ty, id).unwrap_or(id);
                let s = &self.sigs[id];
                if s.in_trait && self.traits.contains_key(&real) {
                    // Trait::method(x): the type comes from the argument.
                    if let (Some(a), true) = (args.first(), s.self_kind != SelfKind::Static) {
                        let mut t = self.unborrowed(a);
                        let mut better = self.lookup(&t, &last);
                        better.retain(|i| !self.sigs[*i].user || self.sigs[*i].trait_name == named);
                        if (better.is_empty() || self.sigs[better[0]].in_trait) && s.self_kind == SelfKind::Value {
                            // `Deserializer::deserialize_any(d, v)`, implemented for `&mut D`.
                            let whole = self.own(a);
                            let on_ref = self.lookup(&whole, &last);
                            if !on_ref.is_empty() && !self.sigs[on_ref[0]].in_trait {
                                t = whole;
                                better = on_ref;
                            }
                        }
                        let id = if better.is_empty() {
                            id
                        } else if better.len() > 1 && args.len() > 1 {
                            self.pick(&t, &better, &args[1..].to_vec(), 0) // `F<u32>` or `F<u64>` for the same type
                        } else {
                            better[0]
                        };
                        return self.inst(id, Some(t), &p.gens);
                    }
                    return self.inst(id, None, &p.gens);
                }
                return self.inst(id, Some(ty), &p.gens);
            }
            // `<_>::infinite()`: whose it is comes out later, but only one trait has such a function.
            if matches!(self.shallow(&ty), Ty::Var(_)) && p.owner.is_some() {
                let mut ids: Vec<usize> = (0..self.sigs.len()).filter(|i| self.sigs[*i].in_trait && self.sigs[*i].user && self.sigs[*i].name == last).collect();
                if ids.len() > 1 {
                    // Of those that are in scope.
                    let strict = self.strict.replace(true);
                    ids.retain(|i| self.can_call(&self.sigs[*i].trait_name));
                    self.strict.set(strict);
                }
                if ids.len() == 1 {
                    return self.inst(ids[0], Some(ty), &p.gens);
                }
                // Several have, and what is wanted here says which: `d[0] = <_>::zero()`.
                if let (Some(w), true) = (self.wanted.take().filter(|w| self.known(w)), ids.iter().all(|i| self.sigs[*i].ret == Ty::Param("Self".to_string()))) {
                    if let Some(id) = self.lookup(&w, &last).first().copied() {
                        self.unify(&ty, &w);
                        return self.inst(id, Some(w), &p.gens);
                    }
                }
            }
            if p.owner.is_none() && !self.is_user(&real) {
                // The program's own go by one name, and are not in `std::array`, whatever they are called.
                if let Some(id) = self.fns.get(&last).copied().filter(|i| !self.sigs[*i].user || is_lib(&last)) {
                    return self.inst(id, None, &p.gens);
                }
            }
            // `size_of::<T>()` is in the prelude now; anything else falls through.
            let any = self.under("Any", &last);
            // `Iterator::cmp(a, b)` is not the `cmp` that all values have.
            let of_iter = real == "Iterator" && !self.under("Iter", &last).is_empty();
            if !any.is_empty() && !of_iter {
                let std_trait = ["Default", "Clone", "Into", "Ord", "PartialOrd", "PartialEq", "ToString", "ToOwned"].contains(&real.as_str());
                let recv = if real == "FromStr" && p.owner.is_none() {
                    None
                } else if !std_trait {
                    Some(ty)
                } else if args.is_empty() {
                    None
                } else {
                    Some(self.unborrowed_tagged(&args[0]))
                };
                return self.inst(any[0], recv, &p.gens);
            }
            if let ("AsciiExt" | "Extend", Some(a)) = (real.as_str(), args.first()) {
                // The old trait whose methods the types have for themselves now; and `Extend::extend(&mut list, more)`.
                let t = strip(&self.shallow(a));
                let ids = self.lookup(&t, &last);
                if !ids.is_empty() {
                    let id = if ids.len() > 1 { self.pick(&t, &ids, &args[1..].to_vec(), line) } else { ids[0] };
                    return self.inst(id, Some(t), &p.gens);
                }
            }
            if ["Iterator", "IntoIterator", "DoubleEndedIterator", "ExactSizeIterator"].contains(&real.as_str()) {
                let ids = self.under("Iter", &last);
                if !ids.is_empty() {
                    let item = match args.first() {
                        Some(a) => self.item_of(a),
                        None => None,
                    };
                    let item = item.unwrap_or(unit());
                    return self.inst(ids[0], Some(con1("Iter", item)), &p.gens);
                }
            }
        } else if let Some(id) = self.fns.get(&last) {
            let id = *id;
            return self.inst(id, None, &p.gens);
        }
        // `use std::mem::*;`
        for module in ["mem", "ptr", "alloc", "cmp", "iter", "hint"] {
            if let (Some(id), 1) = (self.under(module, &last).first(), p.canon.len()) {
                let id = *id;
                return self.inst(id, None, &p.gens);
            }
        }
        if self.strict.replace(false) {
            let found = self.resolve_fn(p, line, args);
            self.strict.set(true);
            return found;
        }
        let first = p.segs[0].as_str();
        let crate_like = p.segs.len() > 1 && first.starts_with(|c: char| c.is_ascii_lowercase()) && !["std", "core", "alloc", "crate", "self", "super"].contains(&first);
        if p.canon[0].ends_with('?') {
            die(line, &format!("`{}` is ambiguous: two glob imports bring something of that name", p.segs[0]));
        }
        let hint = if !crate_like || crate::modules::STD_MODULES.contains(&first) {
            String::new()
        } else {
            format!("\n  (if `{}` is a crate, it has to be in the Cargo.toml of a package: a file on its own has nothing but std)", first)
        };
        die(line, &format!("cannot find `{}`, or Flame Fusion has not learned it yet{}", p.segs.join("::"), hint))
    }

    // The `&X` that `Clone::clone(&x)` or `<&X>::clone(&x)` is about, if it is a reference. Or if it is a Pin, which has Clones of its own.
    fn cloned_by(&self, name: &str, owner: Option<&Ty>, args: &[Ty]) -> Option<Ty> {
        if name != "clone" && name != "clone_from" {
            return None;
        }
        let whose = match (owner, args.first().map(|a| self.tagged(a))) {
            (Some(t), _) => t.clone(),
            (None, Some(Ty::Ref(x) | Ty::RefMut(x))) => *x,
            _ => return None,
        };
        let led = match self.raw(&whose) {
            t if is_mark(&t, "Pin") => return Some(whose),
            t => t,
        };
        if matches!(led, Ty::Ref(_)) { Some(whose) } else { None }
    }

    pub(super) fn arity(&self, name: &str) -> usize {
        if let Some(s) = self.structs.get(name) {
            return s.generics.len();
        }
        if let Some(e) = self.enums.get(name) {
            return e.generics.len();
        }
        match name {
            "Vec" | "VecDeque" | "LinkedList" | "HashSet" | "BTreeSet" | "BinaryHeap" | "Rc" | "Arc" | "ArcWeak" | "RefCell" | "Cell" | "Weak" | "Mutex" => 1,
            "MaybeUninit" | "ManuallyDrop" | "UnsafeCell" | "NonNull" | "*ptr" | "Box" => 1,
            "RwLock" | "OnceLock" | "OnceCell" | "Lazy" | "Sender" | "Receiver" | "LocalKey" | "Poll" | "Iter" => 1,
            "HashMap" | "BTreeMap" => 2,
            "RangeInclusive" | "Pin" => 1,
            _ => 0,
        }
    }

    // Closures go last so the other arguments can pin down their parameter types.
    pub(super) fn check_args(&mut self, args: &Vec<Expr>, tys: &Vec<Ty>) {
        let hoped = self.hoped.take();
        for pass in 0..2 {
            if pass == 1 {
                self.solve_pending();
                // `.fold(Default::default(), |mut all, x| { all.extend(x); all })`, where a set is wanted.
                if let Some((gives, want)) = &hoped {
                    if matches!(self.shallow(gives), Ty::Var(v) if self.kinds[v] == 'a') {
                        self.unify(gives, want);
                    }
                }
            }
            for (a, t) in args.iter().zip(tys) {
                let is_closure = match &a.kind {
                    ExprKind::Closure(_, _, _) => true,
                    _ => false,
                };
                if is_closure != (pass == 1) {
                    continue;
                }
                if is_con(t, "Pattern") {
                    if is_closure {
                        self.check(a, &Ty::Fn(vec![con("char")], Box::new(con("bool"))));
                    } else {
                        self.infer(a);
                    }
                } else {
                    self.check(a, t);
                }
            }
        }
    }

    // `Vec::new_in(a)`, with an allocator of the program's: that is a `std::VecIn`, which asks it for memory.
    fn own_memory(&mut self, p: &Path, args: &Vec<Expr>) -> Option<Path> {
        let n = p.canon.len();
        let named = n > 1 && ["Box", "Vec"].contains(&p.canon[n - 2].as_str());
        if !named || !self.structs.contains_key("std::BoxIn") {
            return None;
        }
        let own = format!("std::{}In", p.canon[n - 2]);
        // `Box::into_raw(b)`, of a Box that has one
        if OF_A_BOX.contains(&p.canon[n - 1].as_str()) {
            let a = args.first()?;
            let t = self.infer(a);
            self.done.insert(a.id);
            if con_name(&self.shallow(&strip(&self.shallow(&t)))) != own {
                return None;
            }
            let mut there = p.clone();
            there.canon[n - 2] = own;
            there.owner_gens = Vec::new();
            return Some(there);
        }
        if !p.canon[n - 1].ends_with("_in") {
            return None;
        }
        let a = args.last()?;
        let t = self.infer(a);
        self.done.insert(a.id);
        let std = |t: &Ty| ["Global", "System", "_"].contains(&con_name(&self.shallow(t)).as_str());
        // (Where that is a type parameter, `Vec<T, A>` is a `std::VecIn` whatever it is.)
        if self.any_memory || std(&t) && !(crate::types::any_memory() && self.env.values().any(std)) {
            return None;
        }
        let mut there = p.clone();
        there.canon[n - 2] = own;
        if there.owner_gens.len() == 1 {
            there.owner_gens.push(con("_"));
        }
        Some(there)
    }

    pub(super) fn call(&mut self, e: &Expr, f: &Expr, args: &Vec<Expr>) -> Ty {
        let outer = self.asked_at.replace(f.id);
        let t = self.call_in(e, f, args);
        self.asked_at.set(outer);
        t
    }

    fn call_in(&mut self, e: &Expr, f: &Expr, args: &Vec<Expr>) -> Ty {
        let want = self.want.take();
        if let ExprKind::Path(p) = &f.kind {
            // `const NEXT: fn(i32) -> i32 = ..`, and then `NEXT(1)`.
            let is_const = p.owner.is_none() && self.consts.get(&p.canon[p.canon.len() - 1]).or(self.consts.get(&p.canon.join("::"))).is_some_and(|t| matches!(self.shallow(&strip(t)), Ty::Fn(_, _)));
            let is_local = is_const || p.segs.len() == 1 && self.local(&p.segs[0]).is_some();
            if self.is_box_new(f) {
                let t = self.infer(&args[0]);
                let t = self.boxed_ty(f, t);
                self.expect.insert(args[0].id, unboxed_once(&t));
                return t;
            }
            if let Some(own) = self.own_memory(p, args) {
                // A `Box<[T], A>` starts as one of an array.
                let want = want.filter(|w| !matches!(self.shallow(w), Ty::Con(n, of) if n == "std::BoxIn" && is_slice(&self.shallow(&of[0]))));
                return self.call_fn(e, f, &own, args, want);
            }
            if self.box_from(p).is_some() && args.len() == 1 {
                let made = self.owner_ty(p);
                if matches!(&args[0].kind, ExprKind::Path(_) | ExprKind::Call(_, _)) {
                    // `Box::<str>::from(Cow::Owned(x.to_owned()))`: a Cow of what is to be in the Box.
                    let t = self.infer(&args[0]);
                    let whole = [Some(made.clone()), want.clone()].into_iter().flatten().map(|t| self.raw(&t)).find(|t| is_own(t) && self.known(&peel_one(t)));
                    if let (Ty::Con(n, of), Some(whole)) = (self.raw(&t), whole) {
                        if n == "Cow" && matches!(self.shallow(&of[0]), Ty::Var(_)) {
                            self.unify(&of[0], &peel_one(&whole));
                        }
                    }
                    if !has_var(&self.resolved(&t)) {
                        self.done.insert(args[0].id);
                    }
                }
                self.unsized_vars.extend(unmark(&made));
                self.want = Some(made.clone());
                let t = self.method(e, &args[0], "into", &Vec::new(), &Vec::new());
                self.want = None;
                self.unify(&t, &made);
                return t;
            }
            if let Some(how) = self.box_step(p) {
                // Nobody looks at memory: the box, the pointer and what is in them are one and the same.
                let t = self.infer(&args[0]);
                let inside = match self.raw(&t) {
                    Ty::Con(n, x) if n == "Box" => x[0].clone(),
                    Ty::RefMut(x) => *x,
                    other => other,
                };
                return match how.as_str() {
                    "Pin::new" => con1("Pin", t),
                    "Box::leak" | "Box::into_raw" => mut_to(inside),
                    "Box::into_inner" => inside,
                    _ => con1("Box", inside),
                };
            }
            if !is_local {
                let c = if p.owner.is_none() { self.value_ctor(&p.canon) } else { None };
                if let Some(c) = c {
                    if p.canon.len() > 1 && !p.owner_gens.is_empty() {
                        let low = self.lower(&Ty::Con(p.canon[p.canon.len() - 2].clone(), p.owner_gens.clone()));
                        let t = self.holes(&low);
                        self.unify(&c.ty, &t);
                    }
                    self.apply_gens(&c.ty, &p.gens);
                    if let Some(w) = &want {
                        self.unify(&c.ty, w);
                    }
                    let tys: Vec<Ty> = c.fields.iter().map(|f| f.ty.clone()).collect();
                    self.check_args(args, &tys);
                    return c.ty;
                }
                // `const NEXT: fn(i32) -> i32;` in a trait or an impl, and then `Self::NEXT(1)`.
                let named_so = p.canon.len() > 1 && !last_of(p).contains(|c: char| c.is_lowercase());
                let holds_fn = named_so && {
                    let owner = self.owner_ty(p);
                    self.assoc_value(f, p, &owner, last_of(p)).is_some_and(|t| matches!(self.shallow(&strip(&t)), Ty::Fn(_, _)))
                };
                if !holds_fn {
                    return self.call_fn(e, f, p, args, want);
                }
            }
        }
        let t = self.infer(f);
        if matches!(self.shallow(&t), Ty::Var(_)) {
            self.solve_pending(); // `digits.map(f)(text)`, where `map` returns an `impl Parser`
        }
        let mut chain = vec![self.shallow(&t)];
        loop {
            let cur = self.shallow(&chain[chain.len() - 1]);
            if let Ty::Fn(ps, r) = &cur {
                self.chains.insert(e.id, chain);
                let told = self.promised_ret(&t);
                if let Some(w) = &want {
                    self.unify(told.as_ref().unwrap_or(r), w); // `let r: Result<&[u8]> = parser(b"012")`
                }
                self.check_args(args, ps);
                return told.unwrap_or(result_of(r));
            }
            match self.deref_step(&cur).or_else(|| self.called_as(&cur)) {
                Some(next) => chain.push(next),
                None => match self.promised_function(&cur) {
                    Some(f) => {
                        let n = chain.len() - 1;
                        chain[n] = f; // an `impl Handler`, where `trait Handler: Fn(u8) -> u8`
                    }
                    None => die(f.line, "this is not callable"),
                },
            }
        }
    }

    // What `f` gives, where `f: F` and `F: Fn() -> T`: a T, with no more methods than that has.
    fn promised_ret(&self, f: &Ty) -> Option<Ty> {
        let tag = self.tag_of(f)?;
        self.promises(&strip_tag(&tag)).into_iter().find_map(|b| match b {
            Ty::Fn(_, r) if has_tag(&r) && !has_proj(&r) => Some(*r),
            _ => None,
        })
    }

    // `let b: Box<Named<[u8]>> = Named::boxed([1, 2]);`: a type parameter that has to be Sized is no `[u8]`, but a `[u8; 2]`,
    // and what comes back becomes the other thing. So this is what is wanted with a hole in such places.
    fn before_unsizing(&mut self, c: &Callee, ret: &Ty, want: &Ty) -> Ty {
        let sig = self.sigs[c.sig].clone();
        if !sig.bounds.iter().any(|b| !b.maybe_unsized && b.const_ty.is_none()) {
            return want.clone();
        }
        let sized: Vec<Ty> = sig.generics.iter().zip(&c.args).filter(|(g, _)| sig.bounds.iter().any(|b| b.name == **g && !b.maybe_unsized)).map(|(_, t)| self.shallow(t)).collect();
        self.with_holes(&sized, ret, want).unwrap_or(want.clone())
    }

    fn with_holes(&mut self, sized: &Vec<Ty>, ret: &Ty, want: &Ty) -> Option<Ty> {
        let (mut r, mut w) = (self.raw(ret), self.raw(want));
        if matches!(r, Ty::Var(_)) {
            return if sized.contains(&r) && (self.has_no_size(&w) || is_mark(&w, "dynfn")) { Some(self.fresh()) } else { None };
        }
        if !matches!((&r, &w), (Ty::Con(n, _), Ty::Con(m, _)) if n == m) {
            (r, w) = (self.shallow(&r), self.shallow(&w)); // one of them says more than the other
        }
        match (&r, &w) {
            (Ty::Ref(a), Ty::Ref(b)) => self.with_holes(sized, a, b).map(ref_to),
            (Ty::RefMut(a), Ty::RefMut(b)) => self.with_holes(sized, a, b).map(mut_to),
            (Ty::Con(n, xs), Ty::Con(m, ys)) if n == m && xs.len() == ys.len() => {
                let news: Vec<Option<Ty>> = xs.iter().zip(ys).map(|(x, y)| self.with_holes(sized, x, y)).collect();
                if news.iter().all(|t| t.is_none()) {
                    return None;
                }
                Some(Ty::Con(n.clone(), news.into_iter().zip(ys).map(|(t, y)| t.unwrap_or(y.clone())).collect()))
            }
            _ => None,
        }
    }

    pub(super) fn call_fn(&mut self, e: &Expr, f: &Expr, p: &Path, args: &Vec<Expr>, want: Option<Ty>) -> Ty {
        let last = &p.canon[p.canon.len() - 1];
        if lends_as(p) && args.len() == 1 && p.owner.is_none() && !self.own_trait(&p.canon[0]) {
            return self.lent_as(e, p, args, want);
        }
        let mut first = Vec::new();
        if p.canon.len() > 1 && !args.is_empty() {
            let t = self.owner_ty(p);
            let owner = con_name(&t);
            let std_trait = !self.known(&t) || self.arity(&owner) == 0 && !self.is_user(&owner);
            let named = p.canon[p.canon.len() - 2].as_str();
            let ids = self.lookup(&t, last);
            let several = ids.len() > 1 || ids.len() == 1 && self.std_way(&t, &ids).is_some();
            // `<Json as Format>::write(x)`: nothing is left to choose, and what the parameter is says what x is.
            let settled = p.owner.is_some() && (!p.owner_gens.is_empty() || ids.iter().filter(|i| self.sigs[**i].trait_name == named).count() < 2) && self.known(&t) && self.traits.get(named).is_some_and(|t| t.generics.len() == p.owner_gens.len()) && !p.owner_gens.iter().any(|g| matches!(g, Ty::Con(n, _) if n == "_"));
            if !settled && (self.traits.contains_key(named) || FMT_TRAITS.contains(&named) || several || (last == "from" || last == "try_from") && self.is_user(&owner) || (std_trait && !is_int(&owner)) || owner == "RangeBounds") {
                let closure = match &args[0].kind {
                    ExprKind::Closure(_, _, _) => true,
                    _ => false,
                };
                if !closure {
                    first.push(self.infer(&args[0]));
                }
                if let ([_, x], true, false) = (args.as_slice(), first.len() == 1 && (self.impls.get(named).is_some_and(|l| l.len() > 1) || named == "Extend" || several || self.known_as(&t).is_some() || self.traits.get(named).is_some_and(|t| !t.generics.is_empty())), matches!(&args[args.len() - 1].kind, ExprKind::Closure(_, _, _))) {
                    first.push(self.infer(x));
                }
            }
        }
        for (a, t) in args.iter().zip(&first) {
            if !has_var(&self.resolved(t)) {
                self.done.insert(a.id);
            }
        }
        self.passed = Some(args.len());
        self.wanted = want.clone();
        let mut i = self.resolve_fn(p, f.line, &first);
        if p.canon.len() > 1 && !self.sigs[i.callee.sig].trait_name.is_empty() && self.sigs[i.callee.sig].user && (!self.given.is_empty() || self.env.contains_key(&p.canon[p.canon.len() - 2])) {
            // `Q::new()` or `<Q as Shape>::new()` with a `Q: Shape` is a Q, of which that is still promised. So is `Shape::new(&q)`.
            let of_trait = p.owner.is_none() && self.traits.contains_key(&p.canon[p.canon.len() - 2]);
            let owner = if of_trait { first.first().map(|t| self.lent_param(t)).filter(|t| self.full_own(t) == self.full_own(&i.callee.self_ty)).unwrap_or_else(unit) } else { self.owner_ty(p) };
            let tr = self.sigs[i.callee.sig].trait_name.clone();
            let decl = self.tag_of(&owner).filter(|tag| !tag.starts_with('&') && self.promises(tag).iter().any(|b| con_name(b) == tr));
            let decl = decl.and_then(|_| self.in_trait(&tr, last).into_iter().find(|d| self.sigs[*d].in_trait && self.gives_more(&self.sigs[*d])));
            if let Some(d) = decl {
                let told = self.inst(d, Some(owner), &p.gens);
                for (a, b) in told.params.iter().zip(&i.params) {
                    self.unify(a, b);
                }
                self.unify(&told.ret, &i.ret);
                i.ret = told.ret;
            } else if ["default", "clone", "from", "from_iter"].contains(&last.as_str()) {
                // (std's traits have no declaration here. Whatever else they give is no Self.)
                let owner = if of_trait { unit() } else { self.owner_ty(p) };
                if let (Ty::Tag(tag, x), false) = (&owner, has_var(&self.resolved(&i.ret))) {
                    if self.full_own(x) == self.full_own(&i.ret) {
                        i.ret = Ty::Tag(tag.clone(), Box::new(i.ret.clone()));
                    }
                }
            }
        }
        if last == "clone" && first.len() == 1 && !self.given.is_empty() {
            // `Clone::clone(&x)` for an x of type T
            let of = self.lent_param(&first[0]);
            if let (Ty::Tag(tag, x), Ty::Con(_, _)) = (&of, self.raw(&i.ret)) {
                if self.full_own(x) == self.full_own(&i.ret) {
                    i.ret = Ty::Tag(tag.clone(), Box::new(i.ret.clone()));
                }
            }
        }
        if ["max", "min", "clamp"].contains(&last.as_str()) && !self.given.is_empty() && !self.sigs[i.callee.sig].user {
            // `Ord::max(a, b)` of two T is a T, and not only what that is a reference to.
            if let Some(t) = first.first().map(|t| self.tagged(t)).filter(|t| matches!(t, Ty::Tag(_, _)) && strip_ref(&self.full(t)) == strip_ref(&self.full(&i.ret))) {
                i.ret = t;
            }
        }
        self.wanted = None;
        self.passed = None;
        let sig = self.sigs[i.callee.sig].clone();
        if let ("try_from", false, Ty::Con(n, a)) = (sig.name.as_str(), sig.user, &i.ret) {
            i.ret = Ty::Con(n.clone(), vec![a[0].clone(), self.fresh()]); // the error is not known yet
        }
        self.calls.insert(f.id, i.callee.clone());
        if self.shots && (sig.user || sig.owner == "iter") {
            i.ret = self.kind_by_path(f, None, i.ret); // before it says what is wanted
        }
        self.relate(&i.callee);
        if let Some(w) = &want {
            if !self.is_object(w) || !self.is_open_assoc(&i.ret) {
                let w = self.before_unsizing(&i.callee, &i.ret, w);
                self.unify(&i.ret, &w);
            }
        }
        if last == "from" && sig.owner == "Rc" && !sig.user && args.len() == 1 && !is_mark(&self.raw(&i.params[0]), "Box") {
            let t = self.infer(&args[0]);
            self.done.insert(args[0].id);
            if is_mark(&self.raw(&t), "Box") {
                i.params[0] = con1("Box", i.params[0].clone()); // `Rc::from(b)` takes what is in the Box, unless an `Rc<Box<..>>` is wanted
            }
        }
        if let (true, Some(arg)) = (last == "from", first.first()) {
            let ids = self.number_froms(i.callee.sig, arg);
            if !ids.is_empty() {
                self.froms.push((f.id, ids, arg.clone()));
                return i.ret;
            }
        }
        if sig.self_kind == SelfKind::Static {
            self.check_args(args, &i.params);
            for a in args.iter().skip(i.params.len()) {
                self.infer(a); // for the `...` of a C function
            }
            if sig.name == "try_from" && !sig.user && args.len() == 1 {
                let from = self.types[args[0].id].clone();
                let made = self.try_result(from, &i.ret);
                self.unify(&made, &i.ret);
                return made;
            }
            if sig.name == "from" && !sig.user && args.len() == 1 {
                let from = self.types[args[0].id].clone();
                if let (Ty::Con(n, x), "Rc") = (self.shallow(&from), sig.owner.as_str()) {
                    if n == "Rc" && is_con(&self.shallow(&x[0]), "str") {
                        return con1("Rc", slice_of(con("u8")));
                    }
                }
                self.pending.push(Pending::Into(from, i.ret.clone()));
            }
            return i.ret;
        }
        if lends_as(p) && args.len() == 1 && !sig.user {
            let t = self.infer(&args[0]);
            if has_var(&self.resolved(&t)) {
                let of = self.owner_ty(p);
                self.unify(&strip(&t), &of);
            }
            return self.lent_as(e, p, args, Some(i.ret));
        }
        // Type::method(receiver, args...)
        let rt = self.infer(&args[0]);
        let mut recv = self.own(&rt);
        if sig.self_kind != SelfKind::Value {
            recv = match recv {
                Ty::Ref(x) | Ty::RefMut(x) => *x,
                other => other,
            };
        }
        if p.owner.is_some() && matches!(self.shallow(&recv), Ty::Var(_)) {
            // `<A as AsMut<[u8]>>::as_mut(&mut x)`: x is an A, wherever A has this method from.
            let owner = self.owner_ty(p);
            if self.known(&owner) {
                self.unify(&recv, &owner);
            }
        }
        // `TryInto::try_into(x)` says whose method it is, and `Vec::concat(&x)` of what.
        let named = con_name(&i.callee.self_ty);
        let is_type = is_int(&named) || is_float(&named) || self.structs.contains_key(&named) || self.enums.contains_key(&named);
        let mine = is_type && self.is_user(&named) && !is_con(&self.shallow(&recv), &named);
        let counted = named == "Rc" && sig.self_kind != SelfKind::Value && con_name(&self.shallow(&recv)) == "Rc" && p.owner.is_none();
        if mine && sig.self_kind != SelfKind::Value || counted {
            // `Slice::len(&list)`, where a list only derefs to a Slice, and `Arc::clone(&r)` with an `Rc<Arc<X>>`.
            let whose = if counted { self.owner_ty(p) } else { i.callee.self_ty.clone() };
            // (The steps from there to here are up to the code generator, which has both types.)
            if let Some(Ty::Ref(led)) = self.led_to(&ref_to(whose), &ref_to(recv.clone())) {
                self.unify(&i.callee.self_ty, &led);
            }
        }
        let by_trait = p.canon.len() > 1 && named == p.canon[p.canon.len() - 2] && !sig.user && !is_type && !is_con(&strip(&self.shallow(&recv)), &named);
        if !by_trait {
            self.unify(&i.callee.self_ty, &recv);
        }
        if is_dyn(&i.callee.self_ty) {
            recv = i.callee.self_ty.clone(); // `<dyn Shape>::area(&circle)`: the circle becomes one first
        }
        self.res.remove(&e.id);
        let outside = sig.owner == "Iter" && p.owner.is_none() && ["Iterator", "DoubleEndedIterator"].contains(&p.canon[p.canon.len() - 2].as_str())
            && (is_borrow(&self.shallow(&rt)) || is_mark(&self.raw(&rt), "Box")) && self.is_user(&con_name(&strip(&self.full(&rt))));
        if outside {
            let t = self.method(e, &args[0], &sig.name, &p.gens, &args[1..].to_vec());
            self.unify(&i.ret, &t);
            return t;
        }
        if !sig.user && (AS_METHODS.contains(&sig.name.as_str()) || self.lends_places(i.callee.sig)) {
            // `method` knows more about these than their signatures say.
            self.solve_pending();
            let of = strip(&self.full(&rt));
            if self.known(&of) && (by_trait || self.lookup(&of, &sig.name).contains(&i.callee.sig)) {
                let t = self.method(e, &args[0], &sig.name, &p.gens, &args[1..].to_vec());
                self.unify(&i.ret, &t);
                return t;
            }
        }
        let slot = match sig.self_kind {
            SelfKind::Mut => mut_to(recv),
            SelfKind::Shared => ref_to(recv),
            _ => recv,
        };
        self.expect.insert(args[0].id, slot);
        self.loosen_extend(i.callee.sig, &i.callee.self_ty, &mut i.params);
        self.check_args(&args[1..].to_vec(), &i.params);
        self.solve_pending();
        i.ret
    }

    // `AsRef::<[u8]>::as_ref(x)` is `x.as_ref()` with that wanted.
    fn lent_as(&mut self, e: &Expr, p: &Path, args: &Vec<Expr>, want: Option<Ty>) -> Ty {
        let to = self.lent_to(p);
        self.want = to.clone().or(want);
        self.of_std.insert(e.id, crate::parser::std_trait_of(&p.canon[1]));
        let t = self.method(e, &args[0], &p.canon[1], &Vec::new(), &Vec::new());
        self.want = None;
        if let Some(to) = to {
            self.unify(&to, &t);
        }
        t
    }

    fn lent_to(&mut self, p: &Path) -> Option<Ty> {
        let to = self.lower(p.owner_gens.first()?);
        let to = self.holes(&to);
        Some(if p.canon[1].ends_with("mut") { mut_to(to) } else { ref_to(to) })
    }

    // `Option::insert(&mut o, 5)` gives a `&mut`: whether that has to be a cell is for a method call to say.
    pub(super) fn lends_places(&self, sig: usize) -> bool {
        let s = &self.sigs[sig];
        let asks = |p: &Ty| matches!(p, Ty::Fn(given, _) if given.iter().any(|x| find_mut(x).is_some())); // `Option::take_if(&mut o, |x| ..)`
        s.self_kind != SelfKind::Static && (find_mut(&s.ret).is_some() || s.params.iter().any(asks) || bounds_in(&s.bounds).iter().any(|(_, b)| asks(b)))
    }

    // `x.fmt(f)`: any of nine traits could be meant, and which one is up to what is in scope.
    pub(super) fn find_fmt(&mut self, e: &Expr, rt: &Ty) -> Res {
        self.solve_pending();
        let mut t = self.shallow(rt);
        while let Ty::Ref(x) | Ty::RefMut(x) = &t {
            t = self.shallow(x);
        }
        let mut own: Vec<usize> = self.lookup_all(&t, "fmt").into_iter().filter(|i| !FMT_TRAITS.contains(&self.sigs[*i].trait_name.as_str())).collect();
        // Of a `T: Debug` it is Debug's, whatever else the type at hand has.
        if !self.given.is_empty() && self.sealed_in(rt).is_some_and(|x| self.by_bound(x, "fmt").is_none()) {
            own.retain(|i| self.is_for_all(*i));
        }
        // `(0.).fmt(f)` next to a trait that only integers have.
        let number = matches!(&t, Ty::Var(_));
        let own: Vec<usize> = own.into_iter().filter(|i| {
            let has = |l: &Vec<ImplInfo>| l.iter().any(|im| self.matches(&im.self_ty, &t, &mut HashMap::new()));
            !number || self.impls.get(&self.sigs[*i].trait_name).is_some_and(has)
        }).collect();
        if !own.is_empty() {
            let found = self.find_method(rt, "fmt", e.line);
            if !FMT_TRAITS.contains(&self.sigs[found.callee.sig].trait_name.as_str()) {
                return found;
            }
            let mut chain = vec![self.shallow(rt)];
            while let Ty::Ref(x) | Ty::RefMut(x) = &chain[chain.len() - 1].clone() {
                chain.push(self.shallow(x));
            }
            return self.found(own[0], t, chain, false);
        }
        let bounded: Vec<String> = self.fmt_bounds.iter().filter(|(b, _)| self.full(b) == self.full(&t)).map(|(_, tr)| tr.clone()).collect();
        let mut traits = if bounded.is_empty() { self.fmt_scopes.get(&e.id).cloned().unwrap_or_default() } else { bounded };
        let user = self.is_user(&con_name(&t));
        traits.retain(|tr| !user || self.has_impl(&t, tr) || tr == "Debug" && self.implements(&t, tr));
        traits.sort();
        traits.dedup();
        if traits.len() > 1 {
            traits.retain(|tr| self.implements(&t, tr)); // `(0..3).fmt(f)` can only be Debug's
        }
        if traits.len() != 1 {
            die(e.line, "cannot tell which trait this `fmt` belongs to; write `fmt::Display::fmt(&x, f)`");
        }
        let id = self.under("Any", &format!("fmt_{}", traits[0]))[0];
        let mut chain = vec![self.shallow(rt)];
        while let Ty::Ref(x) | Ty::RefMut(x) = &chain[chain.len() - 1].clone() {
            chain.push(self.shallow(x));
        }
        self.found(id, t, chain, false)
    }

    // Result<to, _>, with the error filled in once both ends are known.
    pub(super) fn try_result(&mut self, from: Ty, ret: &Ty) -> Ty {
        let to = match self.shallow(ret) {
            Ty::Con(_, a) => a[0].clone(),
            other => other,
        };
        // `T: TryInto<u8>` says which.
        let promised = self.tag_of(&from).and_then(|tag| {
            self.promises(&tag).into_iter().find_map(|b| match b {
                Ty::Con(n, a) if n == "TryInto" => a.into_iter().find(|x| !is_binding(x)),
                _ => None,
            })
        });
        if let (Some(t), false) = (promised, self.known(&to)) {
            self.unify(&to, &t);
        }
        let err = self.fresh();
        self.pending.push(Pending::TryInto(from, to.clone(), err.clone()));
        Ty::Con("Result".to_string(), vec![to, err])
    }

    // Every X that a `dyn Shape` is an `AsRef<X>` for, itself or by a supertrait.
    pub fn seen_as(&self, object: &Ty, tr: &str) -> Vec<Ty> {
        let mut found = Vec::new();
        let mut todo = vec![(con_name(object).trim_start_matches("dyn ").to_string(), payload(object))];
        while let Some((name, args)) = todo.pop() {
            if name == tr && !args.is_empty() {
                if !found.contains(&args[0]) {
                    found.push(args[0].clone());
                }
            } else if self.own_trait(&name) {
                todo.extend(self.supers_of(&name, &args));
            }
        }
        found
    }

    // What the bounds say `.as_ref()` and its like give, for a method that is still std's own.
    pub(super) fn as_ref_target(&self, t: &Ty, name: &str, res: &Res) -> Option<Ty> {
        let tr = match name {
            "as_ref" => "AsRef",
            "as_mut" => "AsMut",
            "borrow" => "Borrow",
            "borrow_mut" => "BorrowMut",
            _ => return None,
        };
        if self.sigs[res.callee.sig].user {
            return None;
        }
        let object = strip(&self.full(&res.recv));
        if is_dyn(&object) && self.pointed_at(t, "as_ref").is_none() {
            // (Several of them, and what is wanted has to tell.)
            let of = self.seen_as(&object, tr);
            return if of.len() == 1 { Some(self.shallow(&of[0])) } else { None };
        }
        let tag = strip_tag(&self.tag_of(t)?);
        self.promises(&tag).into_iter().find_map(|b| match b {
            // `trait BorrowMut<B>: Borrow<B>`
            Ty::Con(n, a) if (n == tr || tr == "Borrow" && n == "BorrowMut") && !a.is_empty() => Some(if matches!(self.stem(&a[0]), Ty::Tag(_, _)) { self.tagged(&a[0]) } else { self.shallow(&a[0]) }),
            _ => None,
        })
    }

    // The T of a `&T` or `&mut T`, by that name.
    pub(super) fn lent_param(&self, t: &Ty) -> Ty {
        let mut of = self.tagged(t);
        while let Ty::Ref(x) | Ty::RefMut(x) = &of {
            of = self.tagged(x);
        }
        of
    }

    // `T::default()`, for a T that is a Box: that is one as well, though it is what is in it that says what that is.
    fn is_boxed_t(&self, t: &Ty) -> bool {
        if self.given.is_empty() || self.trait_methods.contains_key("default") {
            return false;
        }
        let (tag, whole) = (self.tag_of(t), self.raw(t));
        tag.is_some_and(|tag| self.is_promised(&tag, &whole, "Default")) && is_mark(&whole, "Box") && !self.lookup_own(&whole, "default").iter().any(|i| self.sigs[*i].trait_name == "Default")
    }

    // `r.deref()` where the Deref is std's own: what `*r` or `**r` is, a type for every star. As rustc looks for
    // methods, `deref(&self)` fits a `&X` if X has a Deref, and only then a reference to that `&X`; a `&mut X`
    // is always borrowed itself, whatever X is.
    pub(super) fn stars(&self, rt: &Ty, is_mut: bool, settled: bool) -> Option<Vec<Ty>> {
        let known = |x: &Ty| self.known(x) && {
            let theirs = |i: usize| !self.sigs[i].trait_name.starts_with("Deref") || self.own_trait(&self.sigs[i].trait_name);
            // (Of a T, whose `deref` it is has been settled by what was promised. Or it is known to be std's.)
            settled || !self.given.is_empty() && self.sealed_in(rt).is_some() || !self.lookup(x, if is_mut { "deref_mut" } else { "deref" }).into_iter().any(theirs)
        };
        let (x, by_mut) = match self.own(rt) {
            Ty::Ref(x) => (*x, false),
            Ty::RefMut(x) => (*x, true),
            Ty::Con(n, of) if n == "Pin" => return self.stars(&of[0], is_mut, settled), // (one that is told apart from what is in it)
            _ => return self.std_target(rt).filter(known).map(|t| vec![t]),
        };
        if !known(&x) || !by_mut && is_mut {
            return None;
        }
        // Behind a type parameter it does not show that this is a reference.
        if by_mut && !is_mut || self.known_as(rt).is_some_and(|t| !t.starts_with('&')) {
            return Some(vec![x]);
        }
        if let (false, Some(Ty::Tag(tag, _))) = (self.given.is_empty(), self.sealed_in(&x)) {
            if !matches!(self.stem(&x), Ty::Ref(_) | Ty::RefMut(_)) && !self.is_promised(tag, &x, "Deref") {
                return Some(vec![x]);
            }
        }
        let to = match self.own(&x) {
            Ty::RefMut(y) => Some(*y),
            Ty::Ref(y) if !is_mut => Some(*y),
            Ty::Ref(_) => return None,
            _ => self.std_target(&x),
        };
        match to {
            Some(y) => Some(vec![x, y]),
            None if self.deref_step(&x).is_some() => None,
            None => Some(vec![x]),
        }
    }

    // The Target of a type of std's that is no reference and has no `deref` in std.rsi or src/std.
    pub(super) fn std_target(&self, t: &Ty) -> Option<Ty> {
        match self.own(t) {
            Ty::Con(n, args) if is_guard(&n) || ["Box", "Rc", "Arc", "Lazy", "Cow"].contains(&n.as_str()) => Some(args[0].clone()),
            t => contents(&t),
        }
    }
}

// What stands in `t` where `pattern` has the type parameter `name`.
fn opposite(pattern: &Ty, t: &Ty, name: &str) -> Option<Ty> {
    match (pattern, t) {
        (Ty::Param(n), _) if n == name => Some(t.clone()),
        (Ty::Con(n, a), Ty::Con(m, b)) if n == m && a.len() == b.len() => a.iter().zip(b).find_map(|(x, y)| opposite(x, y, name)),
        (Ty::Ref(x), Ty::Ref(y)) | (Ty::RefMut(x), Ty::RefMut(y)) => opposite(x, y, name),
        (Ty::Fn(a, r), Ty::Fn(b, s)) => a.iter().zip(b).find_map(|(x, y)| opposite(x, y, name)).or_else(|| opposite(r, s, name)),
        _ => None,
    }
}
