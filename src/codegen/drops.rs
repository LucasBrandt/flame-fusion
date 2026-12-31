// Dropping, cloning and copying: which types need it, and the code that does it.
use super::*;

// What an Option or a Result does with something that is there already, whether or not it is needed.
pub(super) const INSTEAD: [&str; 7] = ["unwrap_or", "map_or", "or", "and", "xor", "zip", "ok_or"];

impl Gen {
    // Does dropping a value of this type do anything?
    pub fn needs_drop(&mut self, t: &Ty) -> bool {
        if !self.tracks {
            return false;
        }
        match t {
            Ty::Ref(_) | Ty::RefMut(_) => return false,
            _ if is_mark(t, "fnptr") => return false,
            // (Its name is all there is to `show`.)
            Ty::Con(n, args) if args.is_empty() && self.drop_memo.contains_key(n) => return self.drop_memo[n],
            _ => {}
        }
        if self.owns_nothing(t) {
            return false;
        }
        let t = &peel(t);
        let key = show(t);
        if let Some(known) = self.drop_memo.get(&key) {
            return *known;
        }
        let mut seen = Vec::new();
        let answer = self.drops_in(t, &mut seen);
        if !answer {
            seen.into_iter().for_each(|k| { self.drop_memo.insert(k, false); });
        }
        self.drop_memo.insert(key, answer);
        answer
    }

    // A closure of which it is known what it holds, and nothing in there minds being dropped.
    fn owns_nothing(&mut self, t: &Ty) -> bool {
        let Ty::Con(n, args) = t else { return false };
        if n != "closure" {
            return !args.is_empty() && !matches!(mark_of(n, args), Mark::None | Mark::Shared) && n != HELD && self.owns_nothing(&args[0]);
        }
        let Some(Ok(held)) = args.get(1).and_then(|id| self.cx.closure_parts.get(&con_name(id))) else { return false };
        let held = held.clone();
        !held.iter().any(|h| has_var(h) || self.needs_drop(h))
    }

    // A pointer to a function, or a closure that owns nothing: what an expression or a pattern is, with its marks still on.
    pub(super) fn is_idle_code(&mut self, id: usize) -> bool {
        let t = self.cx.exact(&self.cx.types[id]);
        is_mark(&t, "fnptr") || self.owns_nothing(&t)
    }

    // One of these goes into something that does not show what is in it. Where nothing but guards is dropped, nobody would look there.
    pub fn keep_guard(&mut self, t: &Ty) {
        if !self.any_drop && self.needs_drop(t) {
            self.found.want("kept guards".to_string());
        }
    }

    // The same for an Rc or an iterator of these.
    fn drops_hidden(&mut self, t: &Ty, seen: &mut Vec<String>) -> bool {
        let drops = self.drops_in(t, seen);
        if drops && !self.any_drop {
            self.found.want("kept guards".to_string());
        }
        drops
    }

    pub(super) fn drops_in(&mut self, t: &Ty, seen: &mut Vec<String>) -> bool {
        if is_mark(t, "fnptr") || self.owns_nothing(t) {
            return false;
        }
        let t = &peel(t); // an Option<Box<D>> drops a D
        match t {
            Ty::Con(n, _) if ["*ptr", "NonNull", "MaybeUninit", "ManuallyDrop", "PhantomData"].contains(&n.as_str()) => false,
            Ty::Con(n, args) => match n.as_str() {
                "Ref" | "RefMut" | "PeekMut" | "MutexGuard" | "RwLockReadGuard" | "RwLockWriteGuard" => true,
                "Rc" => self.counts || self.drops_hidden(&args[0], seen),
                "Weak" => self.counts,
                "Sender" | "SyncSender" => true,
                "Receiver" => true,
                "Formatter" | "Scope" => false,
                "JoinHandle" => self.any_drop, // what the thread returns, or panics with
                "Waker" => self.any_drop,
                "Future" => self.any_drop,
                // Unless the checker saw that it only borrows: see Cx::borrows_only.
                "Iter" if args.len() > 1 && is_con(&args[1], "borrowed") => false,
                "Iter" => self.drops_hidden(&args[0], seen) || self.any_drop,
                _ => {
                    if n.starts_with("dyn ") {
                        return self.any_drop;
                    }
                    if !self.cx.is_user(n) {
                        return args.iter().any(|a| self.drops_in(a, seen));
                    }
                    let key = show(t);
                    if seen.contains(&key) {
                        return false;
                    }
                    if let Some(known) = self.drop_memo.get(&key) {
                        return *known;
                    }
                    seen.push(key);
                    if self.any_drop && self.cx.has_impl(t, "Drop") {
                        return true;
                    }
                    if self.cx.is_copy(t) {
                        return false;
                    }
                    let drops = self.cx.exact_fields(t).iter().any(|f| self.drops_in(f, seen));
                    if drops {
                        self.drop_memo.insert(show(t), true); // (a no may be due to a type that is still being looked at)
                    }
                    drops
                }
            },
            Ty::Fn(_, _) => self.any_drop,
            _ => false,
        }
    }

    pub fn drop_glue(&mut self, t: &Ty) {
        let c = Callee { sig: self.glue, args: Vec::new(), self_ty: t.clone() };
        self.instance(&c);
    }

    // The variables of those of these fields that have something to drop; `shapes` says what, if not all.
    fn droppable(&mut self, generics: &Vec<Generic>, args: &Vec<Ty>, fields: &Vec<FieldDef>) -> Vec<String> {
        self.shapes.clear();
        let mut names = Vec::new();
        for f in fields {
            let ft = self.cx.field_ty(generics, args, &f.ty);
            let ft = self.cx.exact(&ft);
            if self.needs_drop(&ft) {
                let name = format!("@{}", ident(&f.name));
                if let Some(parts) = self.drop_parts(&ft) {
                    self.shapes.insert(name.clone(), parts);
                }
                names.push(name);
            }
        }
        names
    }

    pub(super) fn glue_text(&mut self, t: &Ty, id: usize) -> String {
        let args = payload(t);
        let name = con_name(t);
        let mut lines = Vec::new();
        if let Some(s) = self.cx.structs.get(&name).cloned() {
            let names = self.droppable(&s.generics, &args, &s.fields);
            lines = self.drop_names(&names);
        } else if let Some(e) = self.cx.enums.get(&name).cloned() {
            let mut arms = Vec::new();
            for v in &e.variants {
                let names = self.droppable(&e.generics, &args, &v.fields);
                let acts = self.drop_names(&names);
                if !acts.is_empty() {
                    arms.push(format!("in {}::{} then {}", type_name(&name), type_name(&v.name), acts.join("; ")));
                }
            }
            if !arms.is_empty() {
                lines.push(format!("case self\n{}\nelse nil\nend", arms.join("\n")));
            }
        }
        // A derived clone() that panics halfway: see runtime/drops.rb.
        self.tidies = self.tidies || !lines.is_empty() && self.cx.derives(&name, "Clone");
        format!("def \u{1}{}\u{2}\n{}\nend", id, indent(&or_nil(lines.join("\n"))))
    }

    // An iterator of the program's that does some of it its own way makes a Rust::OwnIter, which knows what that is called.
    pub fn iter_glue(&mut self, t: &Ty) {
        if !self.ways_of(t).is_empty() {
            self.instance(&Callee { sig: self.iterer, args: Vec::new(), self_ty: t.clone() });
        }
    }

    pub(super) fn iter_text(&mut self, t: &Ty, id: usize) -> String {
        let ways: Vec<String> = self.ways_of(t).iter().map(|(name, c)| format!(", {}: :{}", name, self.name_ref(c))).collect();
        format!("def \u{1}{}\u{2}(at) = Rust::OwnIter.new(at{})", id, ways.join(""))
    }

    // Ruby cannot see that a field is `&T` and not a T, and `deep_dup` would copy what is behind it.
    // So types with such fields are told how to clone themselves. Empty if there is no need.
    pub fn clone_glue(&mut self, t: &Ty) {
        let name = con_name(t);
        let generic = !payload(t).is_empty();
        if !generic && !self.cx.field_types(t).iter().any(|f| self.dup_parts(f).is_some() || has_inside(f, &|x| is_con(x, "RefCell"))) && !self.is_simple(t) && !(self.clones_panic() && self.needs_drop(t)) {
            return;
        }
        if self.cx.derives(&name, "Clone") {
            self.instance(&Callee { sig: self.cloner, args: Vec::new(), self_ty: t.clone() });
        }
        if self.clones_itself(t) {
            self.instance(&Callee { sig: self.copier, args: Vec::new(), self_ty: t.clone() });
        }
    }

    // `#[derive(Copy, Clone)]`: with nothing generic about it, that is a plain copy, whatever the fields do.
    pub(super) fn is_simple(&self, t: &Ty) -> bool {
        let name = con_name(t);
        payload(t).is_empty() && self.cx.derives(&name, "Copy") && self.cx.derives(&name, "Clone") && self.clones_itself(t)
    }

    // Then the clones that were made before that have to go.
    pub(super) fn clones_panic(&self) -> bool {
        self.destructors && self.risky.contains("clone")
    }

    pub(super) fn clone_text(&mut self, t: &Ty, id: usize, how: &str) -> String {
        if how == "deep_dup" && self.is_simple(t) {
            return format!("def \u{1}{}\u{2} = bit_dup", id);
        }
        let args = payload(t);
        let name = con_name(t);
        let (generics, variants) = match (self.cx.structs.get(&name), self.cx.enums.get(&name)) {
            (Some(s), _) => (s.generics.clone(), vec![(String::new(), s.shape, s.fields.clone())]),
            (_, Some(e)) => (e.generics.clone(), e.variants.iter().map(|v| (v.name.clone(), v.shape, v.fields.clone())).collect()),
            _ => return String::new(),
        };
        let derived = self.cx.structs.get(&name).map(|s| s.cloned_at).or(self.cx.enums.get(&name).map(|e| e.cloned_at)).unwrap();
        let mut needed = false;
        let mut arms = Vec::new();
        let mut made: Vec<(String, Ty)> = Vec::new();
        for (variant, shape, fields) in &variants {
            let mut parts = Vec::new();
            for (i, f) in fields.iter().enumerate() {
                let ft = self.cx.field_ty(&generics, &args, &f.ty);
                let refuses = if how == "deep_dup" { clone_place(&self.cx.exact(&ft)) } else { None };
                let ft = self.cx.full(&ft);
                needed = needed || self.dup_parts(&ft).is_some() || refuses.is_some();
                let mut v = self.dup_with(&format!("@{}", ident(&f.name)), &ft, how);
                if let Some(place) = refuses {
                    let site = if place.is_empty() { self.sites.mark(derived.0, derived.1, ',') } else { self.sites.mark_clone(place) };
                    v = self.sites.at_place(&v, site);
                }
                if how == "deep_dup" && i + 1 < fields.len() && self.clones_panic() && self.needs_drop(&ft) {
                    let name = format!("made_{}", made.len());
                    v = format!("({} = {})", name, v);
                    made.push((name, ft));
                    needed = true;
                }
                parts.push(if *shape == Shape::Named { format!("{}: {}", ident(&f.name), v) } else { v });
            }
            let whole = format!("self.class[{}]", parts.join(", "));
            if variant.is_empty() {
                arms.push(whole);
            } else if !fields.is_empty() {
                arms.push(format!("in {}::{} then {}", type_name(&name), type_name(variant), whole));
            }
        }
        if !needed {
            return String::new();
        }
        let body = if self.cx.enums.contains_key(&name) { format!("case self\n{}\nelse self\nend", arms.join("\n")) } else { arms.join("\n") };
        let mut undo = String::new();
        if !made.is_empty() {
            self.shapes.clear();
            for (name, ft) in &made {
                if let Some(parts) = self.drop_parts(ft) {
                    self.shapes.insert(name.clone(), parts);
                }
            }
            let lines = self.drop_names(&made.iter().rev().map(|m| m.0.clone()).collect());
            undo = format!("rescue StandardError\n{}\n  raise\n", indent(&lines.join("\n")));
        }
        format!("def \u{1}{}\u{2}\n{}\n{}end", id, indent(&body), undo)
    }

    // What runtime/refresh.rb has to know for a `clone_from` of such a type. None if that is a clone, and then the old value is dropped.
    pub(super) fn refreshing(&mut self, t: &Ty) -> Option<String> {
        let t = self.cx.exact(t);
        if self.own_clone_from.is_empty() && self.own_clones.is_empty() && (self.asks_capacity || !self.may_be_in_use(&t)) {
            return None;
        }
        self.refresh_plan(&t)
    }

    // May a `clone_from` meet a RefCell in use that is not itself what is cloned?
    fn may_be_in_use(&self, t: &Ty) -> bool {
        // (`clone_from_slice` is asked about the slice.)
        match t {
            Ty::Con(n, args) if n == "RefCell" || is_slice(t) => clone_place(&args[0]).is_some(),
            _ => clone_place(t).is_some_and(|p| !p.is_empty()),
        }
    }

    fn refresh_plan(&mut self, t: &Ty) -> Option<String> {
        let Ty::Con(n, args) = t else { return None };
        if (n == "Box" || n == HELD) && unmark(&args[0]).is_none() && self.own_clone_from.contains(&con_name(&args[0])) {
            // (`impl Clone for Box<Mine>`)
            if let Some(c) = self.cx.callee(&con1("Box", args[0].clone()), "clone_from", &Vec::new()).filter(|c| self.cx.sigs[c.sig].user) {
                return Some(self.own_plan(t, &c, n == HELD));
            }
        }
        if n == "Box" || n == HELD {
            if is_slice(&args[0]) {
                return self.refresh_node("boxed", t, &payload(&args[0]));
            }
            let inside = self.refresh_plan(&args[0])?;
            if clone_place(&args[0]) == Some("") {
                return Some(format!("[:inside, {}, {}, nil, {:?}]", self.copied_and_dropped(t), inside, clone_place(t).unwrap()));
            }
            return Some(if n == HELD && inside.starts_with("[:own_box") { format!("[:held, true, true, {}]", inside) } else { inside });
        }
        if self.own_clone_from.contains(n) {
            let c = self.cx.callee(t, "clone_from", &Vec::new())?;
            return Some(self.own_plan(t, &c, false));
        }
        match n.as_str() {
            // (Only a `Box<[T]>` has a Clone, whatever became of the Box.)
            "Vec" | "Array" => self.refresh_node(if is_slice(t) { "boxed" } else if n == "Array" { "array" } else { "list" }, t, args),
            "LinkedList" => self.refresh_node("linked", t, args),
            "BinaryHeap" => self.refresh_node("heap", t, args),
            "VecDeque" | "HashMap" | "HashSet" => self.refresh_node("afresh", t, args),
            "Option" | "Reverse" | "Result" => self.refresh_node("one", t, args),
            "RefCell" => self.refresh_node("cell", t, args),
            "Cow" => {
                let inside = if is_slice(&args[0]) { con1("Vec", payload(&args[0])[0].clone()) } else { args[0].clone() };
                self.refresh_node("cow", t, &vec![inside])
            }
            // What std clones as a whole.
            _ => clone_place(t).map(|p| format!("[:new, {}, nil, nil, {:?}]", self.copied_and_dropped(t), p)),
        }
    }

    // `kept`: it is that of a Box that is an object of its own.
    fn own_plan(&mut self, t: &Ty, c: &Callee, kept: bool) -> String {
        let (name, by_place) = (self.name_ref(c), self.uses_me(c));
        format!("[:own{}, {}, :{}, {}]", if kept { "_box" } else { "" }, self.copied_and_dropped(t), name, by_place)
    }

    fn refresh_node(&mut self, kind: &str, t: &Ty, inside: &[Ty]) -> Option<String> {
        let many = !["one", "cell", "cow"].contains(&kind);
        let plans: Vec<Option<String>> = inside.iter().map(|x| self.refresh_plan(x)).collect();
        let place = |x: &Ty| clone_place(x).map(|p| format!("{:?}", p)).unwrap_or("nil".to_string());
        if plans.iter().all(|p| p.is_none()) && !(many && inside.iter().any(|x| self.is_heard_cloning(x))) && clone_place(t).is_none() {
            return None;
        }
        let mut node = format!("[:{}, {}", kind, self.copied_and_dropped(t));
        for (plan, x) in plans.into_iter().zip(inside) {
            let plan = plan.unwrap_or_else(|| match clone_place(x) {
                Some(p) => format!("[:new, {}, nil, nil, {:?}]", self.copied_and_dropped(x), p),
                None => format!("[:new, {}]", self.copied_and_dropped(x)),
            });
            node.push_str(&format!(", {}", plan));
        }
        if clone_place(t).is_some() {
            node.push_str(&format!("{}, {}", if inside.len() < 2 { ", nil" } else { "" }, place(t)));
        }
        Some(node + "]")
    }

    // `text` ends in a clone of what is, or has in it, items of type `t`: if one is a RefCell in use, that is to say so at `place`, where std clones them.
    pub(super) fn clone_site(&mut self, text: String, t: &Ty, place: &str) -> String {
        let Some(at) = clone_place(&self.cx.exact(t)) else { return text };
        let site = self.sites.mark_clone(if at.is_empty() { place } else { at });
        match text.rfind(".deep_dup") {
            Some(k) if !text.starts_with("Rust.dup_parts(") => format!("{}{}{}", &text[..k], site, &text[k..]),
            _ => self.sites.at_place(&text, site),
        }
    }

    fn copied_and_dropped(&mut self, t: &Ty) -> String {
        let all = || "true".to_string();
        format!("{}, {}", self.dup_parts(t).unwrap_or_else(all), self.drop_parts(t).unwrap_or_else(all))
    }

    // Is there a Clone in it that the program wrote? (Of a Box, too.)
    fn is_heard_cloning(&self, t: &Ty) -> bool {
        self.inside("own clone", t, &|x| !is_borrow(x) && !is_con(x, "Rc") && !is_con(x, "Weak"), &|x| self.own_clones.contains(&con_name(&peel(x))))
    }

    // How to clone a `t` that has references inside: false for what stays shared, true for what does
    // not, and a list for the parts of a library type. None if all of it is copied. A Symbol is the method to call,
    // that of an `impl Clone for Box<dyn Tr>`: what is in the Box does not know of it.
    pub(super) fn dup_parts(&mut self, t: &Ty) -> Option<String> {
        match t {
            Ty::RefMut(_) => Some("false".to_string()),
            Ty::Ref(x) => {
                // Nobody can tell a number from its copy, nor a string, unless they look at addresses.
                let same = scalar(x) || !self.cx.low && ["str", "String"].contains(&con_name(x).as_str()) && !is_borrow(x);
                if same { None } else { Some("false".to_string()) }
            }
            Ty::Con(n, args) => {
                const HOLDERS: [&str; 28] = [
                    "Vec", "Array", "VecDeque", "LinkedList", "Option", "Result", "tuple", "HashMap", "BTreeMap", "HashSet", "BTreeSet", "BinaryHeap", "Reverse", "Cell",
                    "RefCell", "Bound", "Poll", "Cow", "OnceCell", "OnceLock", "ManuallyDrop", "ControlFlow", "Range", "RangeInclusive", "RangeFrom", "RangeTo", "RangeToInclusive", HELD,
                ];
                if n == "Box" || n == "Pin" {
                    return self.dup_parts(&args[0]);
                }
                if self.boxes_clone && is_dyn(t) {
                    let c = self.cx.callee(&con1("Box", t.clone()), "clone", &Vec::new())?;
                    return Some(format!(":{}", self.name_ref(&c)));
                }
                if !HOLDERS.contains(&n.as_str()) {
                    return None;
                }
                let parts: Vec<Option<String>> = args.iter().map(|a| self.dup_parts(a)).collect();
                if parts.iter().all(|p| p.is_none()) {
                    return None;
                }
                Some(format!("[{}]", parts.into_iter().map(|p| p.unwrap_or("true".to_string())).collect::<Vec<_>>().join(", ")))
            }
            _ => None,
        }
    }

    // A second one of `s`, of which `parts` are to be copied.
    pub(super) fn dup_text(&self, s: &str, parts: &str, how: &str) -> String {
        match parts {
            "false" => s.to_string(),
            _ if parts.starts_with(':') => format!("{}.{}", atom(s), &parts[1..]),
            _ if how == "deep_dup" => format!("Rust.dup_parts({}, {})", s, parts),
            _ => format!("Rust.dup_parts({}, {}, :{})", s, parts, how),
        }
    }

    // A second one of `s`, which is a `t`.
    // Is a copy of the list enough for a clone? A Box that is an object of its own does not show in every type.
    pub(super) fn is_flat(&self, item: &Ty) -> bool {
        scalar(item) && !self.cx.holds_boxes
    }

    pub(super) fn dup_with(&mut self, s: &str, t: &Ty, how: &str) -> String {
        match self.dup_parts(t).as_deref() {
            Some(parts) => self.dup_text(s, parts, how),
            None if scalar(t) => s.to_string(),
            None if self.cx.holds_boxes => format!("{}.{}", atom(s), how), // (a Box in there may not be seen in this type)
            None if matches!(peel(t), Ty::Con(n, args) if n == "tuple" && args.iter().all(|a| scalar(&self.cx.full(a)))) => format!("{}.dup", atom(s)),
            None if matches!(peel(t), Ty::Con(n, args) if n == "Array" && scalar(&self.cx.full(&args[0])) && !is_unit(&self.cx.full(&args[0]))) => format!("{}.flat_dup", atom(s)),
            None => format!("{}.{}", atom(s), how),
        }
    }

    pub(super) fn copied(&mut self, s: &str, t: &Ty) -> String {
        let how = if self.clones_itself(t) { "bit_dup" } else { "deep_dup" };
        let copy = self.dup_with(s, t, how);
        // Another field of a union than the one that was written is a new thing anyway.
        match last_call(s) {
            Some((dot, "load", Some(of))) if of.starts_with("Rust::T::") && crate::options::copied_from(&copy) == Some(s) => format!("{}.read({})", &s[..dot], of),
            _ => copy,
        }
    }

    // `n` times a default. An array half made is dropped again, the last one first as in `[a(), b()]`.
    pub(super) fn filled(&mut self, t: &Ty, n: &str, each: &str) -> String {
        if !self.any_drop || !self.needs_drop(t) {
            return format!("Array.new({}) {}", n, braces("", each));
        }
        self.tidies = true;
        format!("Rust.fill_up({}, {}) {}", n, self.drop_parts(t).unwrap_or("true".to_string()), braces("", each))
    }

    // `{ |x| .. }` for the library calls that clone something many times, if it is not all copied.
    pub(super) fn dup_block(&mut self, t: &Ty) -> String {
        match self.dup_parts(t) {
            Some(_) => format!(" {{ |x| {} }}", self.dup_with("x", t, "deep_dup")),
            None => String::new(),
        }
    }

    // The same for what may be a RefCell that is in use, or have one in it: `place` is where std clones a `t` here.
    pub(super) fn dup_block_at(&mut self, t: &Ty, place: &str) -> String {
        let Some(at) = clone_place(&self.cx.exact(t)) else { return self.dup_block(t) };
        let copy = self.dup_with("x", t, "deep_dup");
        let site = self.sites.mark_clone(if at.is_empty() { place } else { at });
        format!(" {{ |x| {} }}", self.sites.at_place(&copy, site))
    }

    // `deep_dup` is `clone`. If the program wrote that itself, a plain copy must not run it.
    pub(super) fn clones_itself(&self, t: &Ty) -> bool {
        self.inside("clone", t, &|x| self.cx.is_copy(x), &|x| self.cx.is_user(&con_name(x)) && self.cx.has_impl(x, "Clone"))
    }

    // Rust.drop looks at values, and a value does not say whether it was only borrowed. For the
    // likes of `(&T, T)` or `Result<Option<u8>, T>` this spells out which parts to drop: [false, true].
    pub(super) fn drop_parts(&mut self, t: &Ty) -> Option<String> {
        if !self.lends(t, false) {
            return None;
        }
        if !self.needs_drop(t) {
            return Some("false".to_string());
        }
        let mut parts = Vec::new();
        for a in payload(t) {
            let part = self.drop_parts(&a);
            let plain = if self.needs_drop(&a) { "true" } else { "false" };
            parts.push(part.unwrap_or(plain.to_string()));
        }
        Some(format!("[{}]", parts.join(", ")))
    }

    // Is there a reference to something droppable, or something not to touch, among the library types that make up `t`?
    pub(super) fn lends(&mut self, t: &Ty, inside: bool) -> bool {
        match t {
            Ty::Ref(x) | Ty::RefMut(x) => inside && self.needs_drop(x) || self.lends(x, true),
            // An Option with nothing to drop in it may be somebody else's by now, too: dropping empties it.
            Ty::Con(n, args) => {
                // And a long list with nothing in it to drop is not worth walking through each time.
                const PASSED_BY: [&str; 12] = ["Option", "Result", "Poll", "Cow", "Bound", "ControlFlow", "Vec", "VecDeque", "HashMap", "BTreeMap", "HashSet", "BTreeSet"];
                !self.cx.is_user(n) && args.iter().any(|a| self.lends(a, true) || PASSED_BY.contains(&con_name(&strip(a)).as_str()) && !self.needs_drop(a))
            }
            _ => false,
        }
    }

    pub(super) fn drop_value(&mut self, s: &str, t: &Ty) -> String {
        match self.drop_parts(t) {
            Some(parts) => format!("Rust.drop_parts({}, {})", s, parts),
            None => format!("Rust.drop({})", s),
        }
    }

    // `x = Rust.drop(x)`, for a variable that on_exit was told about.
    pub(super) fn drop_name(&self, ruby: &str) -> String {
        match self.shapes.get(ruby) {
            Some(parts) => format!("{} = Rust.drop_parts({}, {})", ruby, ruby, parts),
            None => format!("{} = Rust.drop({})", ruby, ruby),
        }
    }

    // The same where something may look at the variable again if the destructor panics: it is empty by then.
    pub(super) fn drop_now(&self, ruby: &str) -> String {
        if !self.destructors {
            return self.drop_name(ruby);
        }
        let taken = emptied(&[ruby.to_string()]);
        match self.shapes.get(ruby) {
            Some(parts) => format!("Rust.drop_parts({}, {})", taken, parts),
            None => format!("Rust.drop({})", taken),
        }
    }

    // The same for several. A destructor that panics does not keep the others from running, so where
    // there are destructors they go in one call: `b = a = Rust.drop_all(b, a)`.
    pub(super) fn drop_names(&self, names: &Vec<String>) -> Vec<String> {
        if !self.destructors {
            return names.iter().map(|n| self.drop_name(n)).collect();
        }
        let mut out = Vec::new();
        for run in names.chunk_by(|a, b| !self.shapes.contains_key(a) && !self.shapes.contains_key(b)) {
            out.push(if run.len() == 1 { self.drop_name(&run[0]) } else { format!("{} = Rust.drop_all({})", run.join(" = "), run.join(", ")) });
        }
        out
    }

    // A map or set from a list whose duplicates have to be dropped.
    pub(super) fn gather(&mut self, list: &str, to: &Ty) -> Option<String> {
        let n = con_name(to);
        if !["HashMap", "HashSet", "BTreeMap", "BTreeSet", "BinaryHeap"].contains(&n.as_str()) || !self.needs_drop(to) || self.cx.is_user(&n) {
            return None;
        }
        let items: Vec<Ty> = payload(to).into_iter().take(if n.ends_with("Map") { 2 } else { 1 }).collect();
        let item = if items.len() == 2 { tuple(items) } else { items[0].clone() };
        let how = self.collector(to, &unit(), 0);
        let all = self.owning(format!("{}.iter", atom(list)), &con1("Iter", item));
        Some(format!("{}.{}", all, how))
    }

    // What extend() is given: from references to Copy things, those that change in place are copied.
    pub(super) fn own_items(&mut self, items: String, arg: &Expr, list: &Ty) -> String {
        let whole = strip(&self.cx.full(list));
        let have = self.cx.item_of(&self.cx.types[arg.id]).map(|t| self.cx.full(&t));
        if let (Some(have), Some(own)) = (have, self.cx.item_of(&whole)) {
            let own = self.cx.full(&own);
            if show(&peel(&have)) != show(&peel(&own)) && self.is_placed(&own) {
                return format!("{}.map {{ |x| Rust.deref(x) }}", atom(&items)); // the references know their place
            }
            if show(&peel(&have)) != show(&peel(&own)) && !scalar(&own) && con_name(&own) != "char" {
                return format!("{}.copied", atom(&items));
            }
        }
        items
    }

    // Whoever clones an iterator that has its items to itself clones the items, and `zip` cannot look ahead in it.
    pub(super) fn keeping(&mut self, s: String, t: &Ty, from: &Ty) -> String {
        let Ty::Con(n, args) = t else { return s };
        if n != "Iter" || !self.zips && !self.clones {
            return s;
        }
        let list = match con_name(&strip(from)).as_str() {
            "Vec" | "BinaryHeap" => "alloc/src/slice.rs:432:38",
            "Array" => "core/src/array/iter/iter_inner.rs:132:31",
            "Option" | "Result" => "core/src/option.rs:2280:31",
            _ => "core/src/ops/function.rs:166:5",
        };
        let cells = if is_con(&strip(from), "Iter") { String::new() } else { self.cells(&args[0], list) };
        let s = match if self.clones { self.dup_parts(&self.cx.exact(&args[0])) } else { None } {
            Some(parts) => format!("{}.mine({})", atom(&s), parts),
            None if self.zips || !self.cx.is_copy(&args[0]) || self.clones_itself(&args[0]) => format!("{}.mine", atom(&s)),
            None => s,
        };
        s + &cells
    }

    // For an iterator that has items of type `t` to itself, if there may be RefCells in use among them when it is cloned: std clones them at `place`.
    pub(super) fn cells(&self, t: &Ty, place: &str) -> String {
        match clone_place(&self.cx.exact(t)).filter(|_| self.clones) {
            Some(at) => format!(".cells({:?})", if at.is_empty() { place } else { at }),
            None => String::new(),
        }
    }

    pub(super) fn owning(&mut self, s: String, t: &Ty) -> String {
        match t {
            Ty::Con(n, args) if n == "Iter" && self.any_drop && self.needs_drop(&args[0]) => {
                let parts = self.drop_parts(&args[0]).map(|p| format!("({})", p)).unwrap_or_default();
                format!("{}.owning{}", atom(&s), parts)
            }
            _ => s,
        }
    }

    pub(super) fn check_known(&mut self, sig: &Sig, args: &Vec<Expr>, recv: Option<&Ty>, line: usize) {
        if !self.any_drop || sig.user || crate::discards::is_known(sig) {
            return;
        }
        let parts = recv.map(|t| payload(t)).unwrap_or_default();
        let given: Vec<Ty> = args.iter().map(|a| self.own_ty(a)).filter(|t| matches!(t, Ty::Con(_, _))).collect();
        if parts.iter().chain(given.iter()).any(|t| self.needs_drop(t)) {
            die(line, &format!("Flame Fusion has not been taught what `{}` drops, and these values would notice", sig.name));
        }
    }

    // Items that notice when they are cloned or dropped: a list that is to have more of them has those from before one panicked.
    pub(super) fn copies_one_by_one(&mut self, item: &Ty) -> bool {
        self.any_drop && self.needs_drop(item) || !self.own_clones.is_empty() && self.risky.contains("clone") && self.is_heard_cloning(item)
    }

    // Library calls that may throw away something droppable, held or given by value, go through
    // A Result by value whose error notices that it is dropped.
    pub(super) fn drops_error(&mut self, t: &Ty) -> bool {
        self.any_drop && is_con(t, "Result") && payload(t).get(1).is_some_and(|e| self.needs_drop(e))
    }

    pub(super) fn tidy_result(&mut self, s: &str, t: &Ty) -> String {
        self.tidies = true;
        let parts = self.what_drops(&payload(t));
        format!("{}{}", atom(s), parts)
    }

    pub(super) fn what_drops(&mut self, held: &[Ty]) -> String {
        let mut parts = Vec::new();
        for t in held {
            let whole = if self.needs_drop(t) { "true" } else { "false" };
            parts.push(self.drop_parts(t).unwrap_or(whole.to_string()));
        }
        if parts.iter().all(|p| p == "true") { ".tidy".to_string() } else { format!(".tidy({})", parts.join(", ")) }
    }

    // runtime/drops.rb: `.tidy`, with what to drop if not everything inside is owned.
    pub(super) fn tidy(&mut self, sig: &Sig, args: &Vec<Expr>, recv_ty: &Ty) -> Option<String> {
        if !self.any_drop {
            return None;
        }
        let name = sig.name.as_str();
        let list = ["clear", "truncate", "retain_back", "retain", "retain_mut", "dedup", "dedup_by", "dedup_by_key", "resize", "resize_with", "fill", "fill_with"];
        let copies = name == "clone_from" || name == "clone_from_slice";
        let given = INSTEAD.contains(&name);
        if copies && self.refreshing(recv_ty).is_some() || name == "fill" && payload(recv_ty).first().is_some_and(|t| self.refreshing(&t.clone()).is_some()) {
            return None;
        }
        let keyed = ["is_sorted_by_key", "binary_search_by_key", "dedup_by_key", "sort_by_cached_key"].contains(&name);
        let owner = if copies { con_name(recv_ty) } else { sig.owner.clone() };
        let fits = match owner.as_str() {
            "Vec" | "Array" | "VecDeque" | "BinaryHeap" | "HashMap" | "BTreeMap" | "HashSet" | "BTreeSet" if copies => true,
            "BTreeMap" | "BTreeSet" if ["range", "range_mut"].contains(&name) => !matches!(&args[0].kind, ExprKind::Range(a, b, _) if a.iter().chain(b.iter()).any(|x| matches!(self.own_ty(x), Ty::Ref(_)))),
            "BinaryHeap" if ["pop", "into_sorted_vec"].contains(&name) => self.destructors && (self.risky.contains("cmp") || self.risky.contains("partial_cmp")),
            "Vec" | "VecDeque" | "LinkedList" | "BinaryHeap" => list.contains(&name) || keyed,
            "HashMap" | "BTreeMap" => ["insert", "remove", "entry", "retain", "clear", "append", "extend", "into_keys", "into_values"].contains(&name),
            "HashSet" | "BTreeSet" => ["insert", "remove", "retain", "clear", "append", "extend"].contains(&name),
            "Entry" => ["or_insert", "or_insert_with", "or_insert_with_key", "or_default", "insert_entry"].contains(&name),
            "OccupiedEntry" => name == "remove",
            "ControlFlow" => ["break_value", "continue_value"].contains(&name),
            "Iter" => self.destructors && ["fold", "rfold", "try_fold", "try_rfold"].contains(&name),
            "Option" => given || ["filter", "insert", "get_or_insert"].contains(&name),
            "Result" => given || ["ok", "err", "is_ok_and", "is_err_and", "unwrap_or_default", "into_iter"].contains(&name),
            _ => false,
        };
        if !fits {
            return None;
        }
        let mut held: Vec<Ty> = payload(recv_ty).into_iter().filter(|t| !con_name(t).starts_with('[')).collect();
        if sig.owner.contains("Set") {
            held.truncate(1);
        }
        if owner == "Iter" {
            held.clear();
        }
        let ranged = name == "range" || name == "range_mut";
        if ranged {
            held.clear();
        }
        if given || owner == "Iter" || ranged {
            held.push(self.own_ty(&args[0]));
        }
        if keyed {
            if let Some(Ty::Fn(_, key)) = args.last().map(|f| self.own_ty(f)) {
                held.push(*key);
            }
        }
        if !held.iter().any(|t| self.needs_drop(t)) {
            return None;
        }
        self.tidies = true;
        Some(self.what_drops(&held))
    }
}
