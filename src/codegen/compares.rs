// Comparing, ordering, sorting and hashing: who asks whom, and whether anybody could tell.
use super::*;
use crate::parser::BY_CMP;

impl Gen {
    // Whether something in a value of this type compares in ways of its own: such that `test` knows.
    pub(super) fn compares_oddly(&self, t: &Ty, test: &dyn Fn(&str) -> bool) -> bool {
        let parts = |x: &Ty| if self.cx.is_user(&con_name(x)) { self.cx.field_types(x) } else { payload(x) }.iter().map(strip).collect();
        self.leads_to(&strip(t), &parts, &|x| test(&con_name(x)))
    }

    // Something in it has an order of its own, but not the thing itself: `<` there finds its method.
    // So does something without an Ord, whose partial_cmp may have no answer.
    pub(super) fn holds_order(&mut self, t: &Ty) -> bool {
        let partial = |n: &str| self.own_order.contains(n) && !self.cx.derives(n, "Ord") && !self.cx.impls.get("Ord").is_some_and(|l| l.iter().any(|i| con_name(&i.self_ty) == n));
        let itself = con_name(&strip(t));
        self.orders_differ() && !self.splits_order(&itself) && !partial(&itself) && self.compares_oddly(t, &|n| self.splits_order(n) || partial(n))
    }

    pub(super) fn has_order(&mut self, t: &Ty) -> bool {
        self.orders_differ() && self.compares_oddly(t, &|n| self.splits_order(n))
    }

    pub(super) fn holds_ne(&self, t: &Ty) -> bool {
        !self.own_ne.is_empty() && !self.own_ne.contains(&con_name(&strip(t))) && self.compares_oddly(t, &|n| self.own_ne.contains(n))
    }

    // Two LinkedLists are equal if all of their items are, asked with `==`. The other lists ask whether any two are `!=`.
    pub(super) fn asks_eq(&self, t: &Ty) -> bool {
        con_name(&strip(t)) == "LinkedList" && self.holds_ne(t)
    }

    pub fn orders_differ(&self) -> bool {
        !self.own_operators.is_empty() || !self.own_ne.is_empty() || self.own_order.iter().any(|t| !self.one_order.contains(t))
    }

    pub fn splits_order(&self, t: &str) -> bool {
        let has = |tr: &str| self.cx.derives(t, tr) || self.cx.impls.get(tr).map(|l| l.iter().any(|i| con_name(&i.self_ty) == t)).unwrap_or(false);
        self.own_operators.contains(t) || self.own_order.contains(t) && !self.one_order.contains(t) && has("Ord") && has("PartialOrd")
    }

    // What tells the runtime of such a program how a class does it (runtime/orders.rb), if not by its fields.
    pub fn order_of(&self, t: &str) -> Option<&'static str> {
        if self.splits_order(t) {
            Some("SplitOrder")
        } else if self.orders_differ() && self.cx.derives(t, BY_CMP) {
            Some("OneOrder")
        } else {
            None
        }
    }

    // A float somewhere inside a compound type.
    pub(super) fn nested_float(&self, t: &Ty) -> bool {
        let own = !matches!(peel(t), Ty::Ref(_) | Ty::RefMut(_)) && (self.odd_eq.contains(&con_name(t)) || self.own_ne.contains(&con_name(t)));
        !is_float(&con_name(t)) && !own && self.has_float(t)
    }

    fn has_float(&self, t: &Ty) -> bool {
        let parts = |x: &Ty| match x {
            Ty::Ref(x) | Ty::RefMut(x) => vec![*x.clone()],
            Ty::Con(n, args) if self.cx.is_user(n) => [args.clone(), self.cx.field_types(x)].concat(),
            Ty::Con(_, args) => args.clone(),
            _ => Vec::new(),
        };
        self.remembered("float", t, &|| self.leads_to(t, &parts, &|x| matches!(x, Ty::Con(n, _) if is_float(n) || self.odd_eq.contains(n) || self.own_ne.contains(n))))
    }

    // Is Ruby's `==` all there is to comparing two of these? Then nobody has to go through what is in them one by one.
    pub(super) fn plainly_equal(&self, t: &Ty) -> bool {
        let parts = |x: &Ty| match x {
            Ty::Ref(x) | Ty::RefMut(x) => vec![*x.clone()],
            Ty::Con(n, args) if n == "Vec" || n == "Array" => vec![args[0].clone()],
            Ty::Con(n, args) if self.cx.is_user(n) => [args.clone(), self.cx.field_types(x)].concat(),
            Ty::Con(_, args) => args.clone(),
            _ => Vec::new(),
        };
        const PLAIN: [&str; 9] = ["bool", "char", "str", "String", "()", "tuple", "Option", "Result", "Ordering"];
        let odd = |x: &Ty| match x {
            Ty::Ref(x) => self.is_placed(x),
            Ty::RefMut(x) => self.kind(x) != Kind::InPlace, // a cell
            Ty::Con(n, args) if n == "Vec" || n == "Array" => is_unit(&self.cx.full(&args[0])),
            Ty::Con(n, _) if self.cx.is_user(n) => self.odd_eq.contains(n) || self.own_ne.contains(n),
            Ty::Con(n, _) => !is_int(n) && !PLAIN.contains(&n.as_str()),
            _ => true,
        };
        !self.remembered("odd", t, &|| self.leads_to(t, &parts, &odd))
    }

    pub(super) fn compared(&mut self, t: &Ty) {
        let t = strip(t);
        let n = con_name(&t);
        if !self.own_ne.is_empty() && self.leads_to(&t, &|x| self.insides(x), &|x| show(x) != show(&t) && self.asks_eq(x)) {
            die(self.line, &format!("a LinkedList inside of a `{}` compares its items with `==`, other lists with `!=`: Flame Fusion cannot tell them apart there, and `ne` is written by hand", show(&t)));
        }
        if !is_int(&n) && !is_float(&n) && !["bool", "char", "str", "String"].contains(&n.as_str()) {
            let shown = show(&t);
            if !self.compared_types.contains_key(&shown) {
                self.trust(&t);
                self.compared_types.insert(shown, t);
            }
        }
    }

    // Two that are the same Rc are equal if what is in there is Eq, and std asks nobody. `asks_for_same` sees to an Rc that
    // is itself compared; this is about those inside of something else, if it can be noticed.
    fn trust(&mut self, t: &Ty) {
        let counted = RefCell::new(Vec::new());
        self.leads_to(t, &|x| self.insides(x), &|x| {
            if is_con(x, "Rc") && show(x) != show(t) && self.asks_for_same(x) {
                counted.borrow_mut().push(x.clone());
            }
            false
        });
        for rc in counted.into_inner() {
            let item = strip(&payload(&rc)[0]);
            let odd = self.compares_oddly(&item, &|n| self.odd_eq.contains(n));
            if odd || self.leads_to(&item, &|x| self.insides(x), &|x| show(x) == show(&rc)) {
                let names = RefCell::new(HashSet::new());
                let within = |x: &Ty| if self.cx.is_user(&con_name(x)) { Vec::new() } else { self.insides(x) };
                self.leads_to(&item, &within, &|x| {
                    if self.cx.is_user(&con_name(x)) {
                        names.borrow_mut().insert(con_name(x));
                    }
                    false
                });
                self.trusted.extend(names.into_inner());
            }
        }
    }

    pub fn compares_fns(&mut self) -> bool {
        self.fn_items && std::mem::take(&mut self.compared_types).values().any(|t| self.compares_oddly(t, &|n| n == "fn"))
    }

    // A sort whose every step may show, or None if Ruby's own will do.
    pub(super) fn sort(&mut self, r: &str, t: &Ty, name: &str, args: &Vec<Expr>, callee: &Callee, out: &Ty) -> Option<String> {
        let item = payload(t)[0].clone();
        let cached = name == "sort_by_cached_key";
        let by = if cached || name.contains("_by_key") { ":key" } else if name.contains("_by") { ":cmp" } else { "nil" };
        let loud = match args.last() {
            Some(f) if by != "nil" => self.is_loud(f),
            _ => self.cx.callee(&strip(&item), "cmp", &Vec::new()).map(|c| self.is_loud_fn(c.sig)).unwrap_or(false),
        };
        let keyed = match args.last().map(|f| self.own_ty(f)) {
            Some(Ty::Fn(_, key)) if by == ":key" => *key,
            _ => item.clone(),
        };
        let tossed = by == ":key" && self.needs_drop(&keyed);
        let loud = loud || tossed || by != ":cmp" && (self.has_order(&keyed) || self.has_loud_order(&keyed));
        if cached && (!loud || tossed || self.is_placed(&item) || !self.has_order(&keyed) && !self.has_loud_order(&keyed)) {
            return None; // each key is asked for once, and nobody can tell what becomes of it
        }
        let select = name.starts_with("select");
        let doubtful = match args.last() {
            Some(f) if by == ":cmp" => self.is_doubtful(f, 0),
            _ => self.orders_doubtfully(&keyed, &mut Vec::new()),
        };
        if !loud && !doubtful && (name.starts_with("sort_by") || name == "sort" || by == "nil" && !select && self.ties_are_equal(&item)) {
            return None;
        }
        self.sorts = true;
        let (size, _) = self.bytes_of(&item);
        let at = if select { self.val(&args[0]) } else { String::new() };
        // Names of their own: whatever the program calls its variables is in the closure and in the index.
        let (list, place) = if select { (self.temp(), self.temp()) } else { (String::new(), String::new()) };
        let how = if select { place.as_str() } else if name.contains("unstable") { ":unstable" } else { ":stable" };
        let site = self.sites.plant();
        let mut head = format!("{}{}.sort_exactly({}, {}, {}, {}, {}, {}", if select { list.clone() } else { atom(r) }, site, how, by, loud, size, self.cx.is_copy(&item), !self.has_cells(&item));
        if cached {
            // It sorts pairs of a key and a number, an u32 if that saves room.
            let pair = |g: &mut Self, n: &str| g.bytes_of(&Ty::Con("tuple".to_string(), vec![keyed.clone(), con(n)])).0;
            let size = pair(self, "u32").min(pair(self, "usize"));
            head = format!("{}{}.sort_by_cached({}, {}, {}", atom(r), site, size, self.cx.is_copy(&keyed), !self.has_cells(&keyed));
        }
        if tossed {
            head.push_str(&format!(", {}", self.drop_parts(&keyed).unwrap_or("true".to_string())));
        }
        if by != "nil" && self.is_placed(&item) {
            // While it sorts, items are wherever std puts them, but no two are in the same place.
            let ty = self.type_ref(&item);
            head.push_str(&format!(", place: ->(x) {{ Rust::Ptr.temp({}, x).cell }}", ty));
        }
        if by != "nil" {
            let last = &args[args.len() - 1];
            let (inside, text) = self.block_arg(last, false);
            if inside && self.owns_code(last, &text[1..]) {
                // The call consumes the closure, and with it whatever the closure owned.
                let f = free_name("f", &head);
                head = format!("Rust.using({}) {{ |{}| {}, &{}) }}", &text[1..], f, head, f);
            } else {
                head = if inside { format!("{}, {})", head, text) } else { format!("{}){}", head, text) };
            }
        } else {
            head.push(')');
        }
        if !select {
            return Some(head);
        }
        let sig = self.cx.sigs[callee.sig].clone();
        self.filling = Some(callee.clone());
        let rest = self.fill(&sig, &list, callee, &vec![place.clone()], out);
        Some(format!("{}.then {{ |{}| ({} = {}; {}; {}) }}", atom(r), list, place, at, head, rest))
    }

    // Might this comparison contradict itself, as `a.partial_cmp(b).unwrap_or(Equal)` does for NaN? What
    // comes out then depends on which items get compared.
    pub(super) fn is_doubtful(&self, e: &Expr, depth: usize) -> bool {
        match &e.kind {
            ExprKind::Closure(_, body, _) => self.is_doubtful_body(&Block { stmts: Vec::new(), tail: Some(body.clone()) }, depth),
            ExprKind::Path(_) => self.cx.calls.get(&e.id).and_then(|c| self.cx.defs[c.sig].body.as_ref()).is_some_and(|b| self.is_doubtful_body(b, depth)),
            _ => true,
        }
    }

    // The same for the order of a type.
    pub(super) fn orders_doubtfully(&mut self, t: &Ty, seen: &mut Vec<String>) -> bool {
        let own = strip(t);
        let shown = show(&own);
        if seen.contains(&shown) {
            return false;
        }
        seen.push(shown);
        if !self.cx.is_user(&con_name(&own)) {
            return payload(&own).iter().any(|p| self.orders_doubtfully(p, seen));
        }
        match self.cx.callee(&own, "cmp", &Vec::new()) {
            Some(c) if self.cx.sigs[c.sig].user => self.cx.defs[c.sig].body.as_ref().is_some_and(|b| self.is_doubtful_body(b, 0)),
            _ => self.cx.field_types(&own).iter().any(|p| self.orders_doubtfully(p, seen)),
        }
    }

    pub(super) fn is_doubtful_body(&self, body: &Block, depth: usize) -> bool {
        let mut partial = 0;
        let mut certain = 0;
        let mut other = depth > 3;
        walk_block(body, &mut |x| match &x.kind {
            ExprKind::Method(recv, m, _, _) => {
                partial += if m == "partial_cmp" { 1 } else { 0 };
                certain += if matches!((&recv.kind, m.as_str()), (ExprKind::Method(_, p, _, _), "unwrap" | "expect") if p == "partial_cmp") { 1 } else { 0 };
            }
            ExprKind::Binary(op, _, _) => other = other || ["<", ">", "<=", ">="].contains(&op.as_str()),
            ExprKind::Call(f, _) if !other => {
                if let Some(c) = self.cx.calls.get(&f.id) {
                    let sig = &self.cx.sigs[c.sig];
                    other = sig.name == "partial_cmp" || sig.user && self.cx.defs[c.sig].body.as_ref().is_some_and(|b| self.is_doubtful_body(b, depth + 1));
                }
            }
            _ => {}
        });
        other || partial > certain
    }

    // Does evaluating this do anything but compute? What a closure or function calls counts too.
    pub(super) fn is_loud(&self, e: &Expr) -> bool {
        let body = match &e.kind {
            ExprKind::Closure(_, body, _) => &**body,
            ExprKind::Path(_) => return self.cx.calls.get(&e.id).map(|c| self.is_loud_fn(c.sig)).unwrap_or(true),
            _ => return true,
        };
        self.is_loud_body(body)
    }

    pub(super) fn is_loud_body(&self, body: &Expr) -> bool {
        let mut loud = false;
        walk(body, &mut |x| {
            let made = matches!(&x.kind, ExprKind::Call(_, _) | ExprKind::Method(_, _, _, _) | ExprKind::Struct(_, _, _));
            loud = loud || made && self.destructors && self.cx.has_drop_glue(&self.own_ty(x), 0) || match &x.kind {
                ExprKind::Assign(_, _, _) => true,
                ExprKind::Macro(name, _) => name != "format" && name != "vec" && name != "matches",
                ExprKind::Method(_, m, _, _) => match self.cx.res.get(&x.id) {
                    Some(r) if self.cx.sigs[r.callee.sig].user => self.is_loud_fn(r.callee.sig),
                    Some(r) => {
                        let s = &self.cx.sigs[r.callee.sig];
                        s.self_kind == SelfKind::Mut || self.cx.is_cell(&s.owner)
                    }
                    None => m != "cmp" && m != "partial_cmp",
                },
                ExprKind::Call(f, _) => match self.cx.calls.get(&f.id) {
                    Some(c) if self.cx.sigs[c.sig].user => self.is_loud_fn(c.sig),
                    Some(_) => false,
                    None => !matches!(&f.kind, ExprKind::Path(p) if p.canon[p.canon.len() - 1].starts_with(|c: char| c.is_uppercase())),
                },
                _ => false,
            };
        });
        loud
    }

    // A function's body is not checked here, so this one goes by the look of it.
    pub(super) fn is_loud_fn(&self, sig: usize) -> bool {
        self.cx.defs[sig].body.as_ref().map(|b| self.audible.hears(b)).unwrap_or(false)
    }

    // Are two items of this type that compare as equal the same to anyone who looks?
    pub(super) fn ties_are_equal(&self, t: &Ty) -> bool {
        let n = con_name(t);
        match t {
            Ty::Ref(x) => self.ties_are_equal(x),
            _ if is_int(&n) || ["bool", "char", "str", "String", "()"].contains(&n.as_str()) => true,
            Ty::Con(_, args) if ["tuple", "Vec", "Option", "Result", "Reverse"].contains(&n.as_str()) => args.iter().all(|a| con_name(a).starts_with('[') || self.ties_are_equal(a)),
            Ty::Con(_, args) if n == "Array" => self.ties_are_equal(&args[0]),
            _ => self.cx.is_user(&n) && self.cx.derives(&n, "Ord") && self.cx.derives(&n, "PartialOrd"),
        }
    }

    // Is there a cell right inside a value of this type?
    pub(super) fn has_cells(&self, t: &Ty) -> bool {
        let parts = |x: &Ty| match x {
            Ty::Con(n, args) if ["tuple", "Option", "Result", "Reverse", "Array"].contains(&n.as_str()) => args.clone(),
            Ty::Con(n, _) if self.cx.is_user(n) && !self.cx.is_copy(x) => self.cx.field_types(x),
            _ => Vec::new(),
        };
        self.leads_to(t, &parts, &|x| matches!(x, Ty::Con(_, _)) && self.cx.is_cell(&con_name(x)))
    }

    pub(super) fn watch_tree(&mut self, sig: &Sig, t: &Ty, line: usize) {
        if sig.user || !["BTreeMap", "BTreeSet"].contains(&sig.owner.as_str()) {
            return;
        }
        self.trees = self.trees || self.loud_order && payload(&strip(t)).first().map(|k| self.has_loud_order(k)).unwrap_or(true);
        if self.loud_order && sig.name == "split_off" {
            let key = payload(&strip(t)).first().cloned().unwrap_or(unit());
            if self.has_loud_order(&key) {
                die(line, "the order of these keys does more than compare, and Flame Fusion does not know how often `split_off` asks for it");
            }
        }
    }

    // Is there a `max`, `min` or `clamp` that somebody wrote for just this type? Not if it is a reference or a Box.
    pub(super) fn has_own_max(&self, t: &Ty) -> bool {
        self.own_max.contains(&con_name(t)) && (matches!(self.cx.own(t), Ty::Con(n, _) if n != "Box" && n != HELD) || self.has_for_ref(t, "Ord"))
    }

    // `impl Ord for &Dog`, asked about a `&Dog`.
    pub fn has_for_ref(&self, t: &Ty, tr: &str) -> bool {
        self.for_refs.get(&con_name(t)).is_some_and(|l| l.iter().any(|(of, by)| *of == tr && self.cx.matches(by, t, &mut HashMap::new())))
    }

    pub(super) fn has_loud_order(&mut self, t: &Ty) -> bool {
        self.compares_oddly(t, &|n| self.loud_orders.contains(n))
    }

    // `made().hash(&mut h)`: each part of it goes in on its own, but it is made once.
    pub(super) fn hash_once(&mut self, x: &str, t: &Ty, h: &str, ht: &Ty) -> String {
        if self.is_inert(x) && self.is_inert(h) {
            return self.hash_into(x, t, h, ht);
        }
        let (own, by) = (self.temp(), self.temp());
        let all = self.hash_into(&own, t, &by, ht);
        if self.is_inert(h) && all.matches(&own).count() == 1 {
            return self.hash_into(x, t, h, ht);
        }
        format!("({} = {}; {} = {}; {})", own, x, by, h, all)
    }

    // Feeds a value to a Hasher the way #[derive(Hash)] would, call for call. `ht` is the hasher's type.
    pub(super) fn hash_into(&mut self, s: &str, t: &Ty, h: &str, ht: &Ty) -> String {
        if let Ty::Ref(x) | Ty::RefMut(x) = t {
            // Where somebody takes addresses, a reference to a number is a place.
            if self.has_for_ref(t, "Hash") {
                if let Some(c) = self.cx.callee(t, "hash", &vec![Ty::RefMut(Box::new(ht.clone()))]) {
                    return format!("{}.{}({})", atom(s), self.name_ref(&c), h);
                }
            }
            let inner = if self.wants_cell(t) { format!("Rust.deref({})", strip_parens(s)) } else { s.to_string() };
            return self.hash_into(&inner, x, h, ht);
        }
        if is_held(t) {
            return self.hash_into(&format!("{}.v", atom(s)), &unmark(t).unwrap(), h, ht);
        }
        let own = strip(t);
        let n = con_name(&own);
        if self.cx.has_impl(&own, "Hash") {
            if let Some(c) = self.cx.callee(&own, "hash", &vec![Ty::RefMut(Box::new(ht.clone()))]) {
                return format!("{}.{}({})", atom(s), self.name_ref(&c), h);
            }
        }
        let args = payload(&own);
        if is_int(&n) {
            return self.hash_write(h, ht, &n, s);
        }
        match n.as_str() {
            "bool" => return self.hash_write(h, ht, "u8", &format!("({} ? 1 : 0)", atom(s))),
            "char" => return self.hash_write(h, ht, "u32", &format!("{}.ord", atom(s))),
            "str" | "String" => return self.hash_write(h, ht, "str", s),
            "std::OsStr" | "std::OsString" => {
                let lead = self.hash_write(h, ht, "length_prefix", &format!("{}.bytesize", atom(s)));
                return format!("{}; {}", lead, self.hash_write(h, ht, "", &format!("{}.bytes", atom(s))));
            }
            "std::Path" | "std::PathBuf" => {
                let name = self.hash_write(h, ht, "", "name.bytes");
                let bits = self.hash_write(h, ht, "usize", "bits");
                return format!("{}.hash_chunks.then {{ |names, bits| names.each {{ |name| {} }}; {} }}", atom(s), name, bits);
            }
            "()" | "PhantomData" => return "nil".to_string(),
            "Rc" | "Cow" => return self.hash_into(&format!("{}.v", atom(s)), &args[0], h, ht),
            "Ordering" => return self.hash_write(h, ht, "i8", &format!("{}.discr", atom(s))),
            "Range" | "RangeInclusive" | "RangeFrom" | "RangeTo" | "RangeToInclusive" => {
                let mut parts = Vec::new();
                if !n.starts_with("RangeTo") {
                    parts.push(self.hash_into(&format!("{}.start", atom(s)), &args[0], h, ht));
                }
                if n != "RangeFrom" {
                    parts.push(self.hash_into(&format!("{}.end", atom(s)), &args[0], h, ht));
                }
                if n == "RangeInclusive" {
                    parts.push(self.hash_write(h, ht, "u8", &format!("({}.is_a?(Rust::SpentRange) ? 1 : 0)", atom(s))));
                }
                return format!("({})", parts.join("; "));
            }
            "Discriminant" => return self.hash_write(h, ht, "isize", &format!("{}[1]", atom(s))),
            _ => {}
        }
        if n == "tuple" {
            let mut parts = Vec::new();
            for (i, a) in args.iter().enumerate() {
                parts.push(self.hash_into(&format!("{}[{}]", atom(s), i), a, h, ht));
            }
            return parts.join("; ");
        }
        let maps = n == "BTreeMap";
        if maps || ["Vec", "Array", "VecDeque", "LinkedList", "BTreeSet"].contains(&n.as_str()) {
            let lead = self.hash_write(h, ht, "length_prefix", &format!("{}.size", atom(s)));
            let item = match &args[0] {
                Ty::Con(item, of) if of.is_empty() && (n == "Vec" || n == "Array") => item.clone(),
                _ => String::new(),
            };
            if is_int(&item) {
                // A slice of numbers is written in one go, but not one of Boxes or Wrappings of them.
                let bytes = format!("{}.flat_map {{ |x| x.to_bytes(:{}) }}", atom(s), item);
                return format!("{}; {}", lead, self.hash_write(h, ht, "", if item == "u8" { s } else { &bytes }));
            }
            let inner = self.hash_into("x", &if maps { tuple(args.clone()) } else { args[0].clone() }, h, ht);
            return format!("{}; {}.each {{ |x| {} }}", lead, atom(s), inner);
        }
        if n == "Option" {
            let inner = self.hash_into("x", &args[0], h, ht);
            let lead = self.hash_write(h, ht, "isize", &format!("{}.discr", atom(s)));
            return format!("{}; {}.map {{ |x| {} }}", lead, atom(s), inner);
        }
        if self.cx.is_user(&n) {
            // `impl Hash for Box<Mine>`: then a Mine has none.
            if let Some(c) = self.cx.callee(&con1("Box", own.clone()), "hash", &vec![Ty::RefMut(Box::new(ht.clone()))]).filter(|c| self.cx.sigs[c.sig].user) {
                return format!("{}.{}({})", atom(s), self.name_ref(&c), h);
            }
        }
        // A type that contains itself takes a function that calls itself.
        let key = show(&own);
        if let Some(i) = self.hashing.iter().position(|(k, _)| *k == key) {
            self.hashing[i].1 = true;
            return format!("hash_{}.({})", i, s);
        }
        let depth = self.hashing.len();
        self.hashing.push((key.clone(), false));
        let mut text = self.hash_fields(s, &own, h, ht);
        if self.hashing[depth].1 {
            let x = format!("x_{}", depth);
            text = format!("(hash_{} = ->({}) {{ {} }}).({})", depth, x, self.hash_fields(&x, &own, h, ht), s);
        }
        self.hashing.truncate(depth);
        text
    }

    pub(super) fn hash_fields(&mut self, s: &str, own: &Ty, h: &str, ht: &Ty) -> String {
        let n = con_name(own);
        let args = payload(own);
        let mut parts = Vec::new();
        if let Some(d) = self.cx.structs.get(&n).cloned() {
            for f in &d.fields {
                let ft = self.cx.field_ty(&d.generics, &args, &f.ty);
                let ft = self.cx.full(&ft);
                // Ruby's own ranges: `begin` and `end`.
                let part = if is_range(own) { format!("{}.{}", atom(s), if f.name == "start" { "begin" } else { "end" }) } else { format!("{}.instance_variable_get(:@{})", atom(s), ident(&f.name)) };
                parts.push(self.hash_into(&part, &ft, h, ht));
            }
            return format!("({})", parts.join("; "));
        }
        if let Some(d) = self.cx.enums.get(&n).cloned() {
            let class = if self.cx.is_user(&n) { type_name(&n) } else { self.ctor_name(own, "", false) };
            if d.variants.is_empty() {
                return "nil".to_string(); // nobody can have one
            }
            let lead = self.hash_write(h, ht, &crate::consteval::discr_type(&d.repr), &format!("{}.discr", atom(s)));
            let mut arms = Vec::new();
            for v in &d.variants {
                let mut acts = if d.variants.len() > 1 { vec![lead.clone()] } else { Vec::new() };
                for f in &v.fields {
                    let ft = self.cx.field_ty(&d.generics, &args, &f.ty);
                    let ft = self.cx.full(&ft);
                    acts.push(self.hash_into(&format!("{}.instance_variable_get(:@{})", atom(s), ident(&f.name)), &ft, h, ht));
                }
                let variant = if class.is_empty() { v.name.clone() } else { format!("{}::{}", class, type_name(&v.name)) };
                arms.push(format!("in {} then {}", variant, or_nil(acts.join("; "))));
            }
            return format!("(case {}\n{}\nend)", s, arms.join("\n"));
        }
        if n == "fn" {
            self.wants_low = true;
            return self.hash_write(h, ht, "usize", &format!("Rust::Ptr.code({}, Rust::T::Unit).addr", s));
        }
        if n == "*ptr" || n == "NonNull" {
            return format!("{}.write_int({}.addr, :usize)", atom(h), atom(s));
        }
        if n == "ThreadId" {
            return format!("{}.write_int({}.n, :u64)", atom(h), atom(s));
        }
        die(self.line, &format!("cannot hash `{}`", show(own)))
    }

    // One `hasher.write_xyz(x)`.
    pub(super) fn hash_write(&mut self, h: &str, ht: &Ty, what: &str, x: &str) -> String {
        if let Ty::RefMut(_) = ht {
            return self.hash_write(&format!("{}.v", atom(h)), &hasher(ht), what, x);
        }
        if is_boxed_dyn(ht) {
            return self.hash_write(&format!("{}.v", atom(h)), &strip(ht), what, x);
        }
        if con_name(ht) == "DefaultHasher" {
            return match what {
                "" => format!("{}.write({})", atom(h), x),
                "str" => format!("{}.write_str({})", atom(h), x),
                "length_prefix" => format!("{}.write_int({}, :usize)", atom(h), x),
                _ => format!("{}.write_int({}, :{})", atom(h), x, what),
            };
        }
        let name = if what.is_empty() { "write".to_string() } else { format!("write_{}", what) };
        match self.cx.callee(ht, &name, &Vec::new()) {
            Some(c) => self.call_sig(&c, h, &vec![x.to_string()], &unit()),
            None => die(self.line, &format!("cannot hash into `{}`", show(ht))),
        }
    }
}
