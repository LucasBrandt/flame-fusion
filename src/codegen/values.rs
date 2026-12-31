// Expressions as values: what has to be copied, held in a variable, or turned into the type that is wanted.
use super::*;

// Items that are there already, or come out of a collection: nobody notices when they are asked for.
pub(super) fn is_still(items: &Expr) -> bool {
    match &items.kind {
        ExprKind::Array(_, _) | ExprKind::Macro(_, _) | ExprKind::Range(_, _, _) | ExprKind::Repeat(_, _, _) => true,
        ExprKind::Method(x, m, _, args) => ["iter", "into_iter", "cloned", "copied", "clone", "to_vec", "bytes", "chars", "rev", "drain"].contains(&m.as_str()) && args.iter().all(is_still) && (is_still(x) || matches!(&x.kind, ExprKind::Path(_) | ExprKind::Field(_, _)) && m != "cloned" && m != "copied" && m != "rev"),
        ExprKind::Str(_) => true,
        ExprKind::Path(_) | ExprKind::Field(_, _) => false, // who knows
        ExprKind::Ref(_, x) => is_still(x) || matches!(&x.kind, ExprKind::Path(_) | ExprKind::Field(_, _)),
        _ => false,
    }
}

// A function, or some of them in an Option, an array or the like: these are Copy if all in them is.
pub(super) fn carries_code(t: &Ty) -> bool {
    match t {
        Ty::Fn(_, _) => true,
        Ty::Con(n, args) if mark_of(n, args) == Mark::Code => carries_code(&args[0]),
        Ty::Con(n, args) => ["Option", "Result", "tuple", "Array"].contains(&n.as_str()) && args.iter().any(carries_code),
        _ => false,
    }
}

// `Rc<RefCell<L>>` and `Rc<RefCell<dyn Listener>>`: the L and the `dyn Listener`.
pub(super) fn cell_of_object(have: &Ty, want: &Ty) -> Option<(Ty, Ty)> {
    let (Ty::Con(n, a), Ty::Con(m, b)) = (peel(have), peel(want)) else { return None };
    if n != m || a.is_empty() || b.is_empty() {
        return None;
    }
    if n == "Rc" {
        return cell_of_object(&a[0], &b[0]);
    }
    let (x, y) = (peel(&a[0]), peel(&b[0]));
    let turns = ["RefCell", "Mutex", "RwLock", "Cell", "UnsafeCell"].contains(&n.as_str()) && con_name(&y).starts_with("dyn ") && !con_name(&x).starts_with("dyn ") && !matches!(y, Ty::Ref(_) | Ty::RefMut(_));
    if turns { Some((x, y)) } else { None }
}

// What a reference or a Box leads to.
pub fn behind(t: &Ty) -> Option<Ty> {
    match t {
        Ty::Ref(x) | Ty::RefMut(x) => Some(*x.clone()),
        Ty::Con(n, args) if n == "Box" || n == HELD => Some(args[0].clone()),
        _ => None,
    }
}

impl Gen {
    // Would anybody notice this default value being made for nothing?
    pub(super) fn is_noticed(&mut self, made: &str, t: &Ty) -> bool {
        made.contains('\u{1}') || self.needs_drop(t)
    }

    // `T::default()`, for a T that derives it.
    pub(super) fn is_derived_default(&mut self, e: &Expr, t: &Ty) -> bool {
        let ExprKind::Call(f, _) = &e.kind else { return false };
        let called = self.cx.calls.get(&f.id).map(|c| &self.cx.sigs[c.sig]);
        called.is_some_and(|s| !s.user && s.name == "default") && self.cx.is_user(&con_name(t)) && self.cx.callee(t, "default", &Vec::new()).is_none()
    }

    // `s` in a Box, if that is an object of its own.
    pub(super) fn boxed_up(&self, s: String, t: &Ty) -> String {
        if is_held(t) { format!("Rust::Held.new({})", s) } else { s }
    }

    pub(super) fn default_of(&mut self, t: &Ty) -> String {
        let t = &replaceable(t.clone(), || true); // a trait object has none, but a Box of one may
        if is_own(t) && self.cx.impls.contains_key("Default") {
            // `impl Default for Box<RawValue>`
            let c = self.cx.callee(t, "default", &Vec::new());
            if let Some(c) = c.filter(|c| is_own(&self.cx.sigs[c.sig].self_ty)) {
                return format!("{}.{}", self.class_ref(&peel(t)), self.name_ref(&c));
            }
        }
        // (Where that got lost, it is clear only if the program has no more than one of the two.)
        let lock = is_mark(t, "LazyLock");
        let lazy_known = lock || is_mark(t, "LazyCell") || self.cx.lazy.get() != (true, true);
        let t = &peel(t);
        match t {
            Ty::Con(n, args) => match n.as_str() {
                "kept box" => format!("Rust::Held.new({})", self.default_of(&args[0])),
                "f64" => "0.0".to_string(),
                "f32" => "0.0.f32".to_string(),
                "bool" => "false".to_string(),
                "char" => ":\"\\0\"".to_string(),
                "String" | "str" | "std::OsStr" => "+\"\"".to_string(),
                "std::CStr" => return self.default_of(&ref_to(t.clone())), // nobody has one but by reference
                "Vec" | "VecDeque" | "LinkedList" => "[]".to_string(),
                "HashMap" => self.table(t, None, None).unwrap_or("{}".to_string()),
                "HashSet" => self.table(t, None, None).unwrap_or("Set[]".to_string()),
                "Iter" => match args.get(1) {
                    Some(Ty::Con(adapter, of)) if !of.is_empty() => {
                        let mut parts = Vec::new();
                        for t in of {
                            let d = self.default_of(t);
                            parts.push(self.to_iter(&d, t));
                        }
                        let rest = if parts.len() > 1 { format!("({})", parts[1]) } else { String::new() };
                        format!("{}.{}{}", atom(&parts[0]), adapter, rest)
                    }
                    _ => "Rust::Iter.empty".to_string(),
                },
                "BTreeMap" | "BTreeSet" | "BinaryHeap" | "DefaultHasher" => format!("Rust::{}.new", n),
                "Option" => "None".to_string(),
                "()" => "nil".to_string(),
                "Range" => {
                    let (lo, hi) = (self.default_of(&args[0]), self.default_of(&args[0]));
                    self.range_lit(Some(lo), Some(hi), false, t)
                }
                "RangeFull" => "(nil..)".to_string(),
                "*ptr" if self.cx.low => format!("Rust::Ptr.null({})", self.type_ref(&args[0])),
                "Lazy" if lazy_known => {
                    let class = if lock || !self.cx.lazy.get().0 { "LazyLock" } else { "Lazy" };
                    format!("Rust::{}.new {}", class, braces("", &self.default_of(&args[0])))
                }
                "Weak" => "Rust::Weak.new(nil)".to_string(),
                "Once" | "OnceLock" | "Condvar" => format!("Rust::{}.new", n),
                "OnceCell" => "Rust::OnceCell.new(None)".to_string(),
                "Rc" => format!("Rust::Rc.new({})", self.default_of(&args[0])),
                "RefCell" | "Cell" | "UnsafeCell" | "Mutex" | "RwLock" => format!("Rust::{}.new({})", n, self.default_of(&args[0])),
                "Array" => {
                    let count = &con_name(&args[1])[1..];
                    let each = self.default_of(&args[0]);
                    self.filled(&args[0], count, &each)
                }
                "tuple" => {
                    let mut parts = Vec::new();
                    for a in args {
                        parts.push(self.default_of(a));
                    }
                    format!("Tuple[{}]", parts.join(", "))
                }
                _ => {
                    if is_int(n) {
                        return "0".to_string();
                    }
                    if n == "Cow" {
                        // The owned kind, of nothing.
                        let owned = match &args[0] {
                            x if is_con(x, "str") => con("String"),
                            x if is_slice(x) => con1("Vec", payload(x)[0].clone()),
                            x => x.clone(),
                        };
                        return format!("Rust::Cow::Owned[{}]", self.default_of(&owned));
                    }
                    if n == "AtomicPtr" && self.cx.low {
                        return format!("Rust::Atomic.new(Rust::Ptr.null({}), :ptr)", self.type_ref(&args[0]));
                    }
                    if n == "AtomicPtr" {
                        return "Rust::Atomic.new(nil, :ptr)".to_string();
                    }
                    if n.starts_with("Atomic") {
                        return format!("Rust::Atomic.new({}, :{})", if n == "AtomicBool" { "false" } else { "0" }, n[6..].to_lowercase());
                    }
                    if let Some(c) = self.cx.callee(t, "default", &Vec::new()) {
                        let class = self.class_ref(t);
                        return format!("{}.{}", class, self.name_ref(&c));
                    }
                    self.derived_default(t)
                }
            },
            Ty::RefMut(x) if !self.cx.low && !is_slice(x) && !is_con(x, "str") => "nil".to_string(), // a `*mut T`: only these have one
            Ty::Ref(x) | Ty::RefMut(x) if ["str", "std::OsStr", "String", "Vec"].contains(&con_name(x).as_str()) => self.default_of(x),
            // `impl Default for &Styles`
            Ty::Ref(x) if self.cx.is_user(&con_name(x)) || self.cx.in_rust(&con_name(x)) => match self.cx.callee(t, "default", &Vec::new()) {
                Some(c) if self.cx.sigs[c.sig].owner.starts_with('&') => format!("{}.{}", self.class_ref(x), self.name_ref(&c)),
                _ => die(self.line, &format!("no default value for `{}`", show(t))),
            },
            other => die(self.line, &format!("no default value for `{}`", show(other))),
        }
    }

    // It prints the type it stands for, so it has to know.
    pub(super) fn phantom(&mut self, t: &Ty) -> String {
        let name = self.name_or_not(&self.cx.exact(&payload(t)[0]));
        if name == "?" { "Rust::PhantomData[nil]".to_string() } else { format!("Rust::PhantomData[{:?}]", name) }
    }

    pub(super) fn derived_default(&mut self, t: &Ty) -> String {
        if is_con(t, "PhantomData") {
            return self.phantom(t);
        }
        let name = con_name(t);
        let args = payload(t);
        let class = self.class_ref(t);
        let boxed = self.cx.impls.get("Default").is_some_and(|l| l.iter().any(|i| is_own(&i.self_ty) && con_name(&i.self_ty) == name));
        if boxed && !self.cx.implements(t, "Default") {
            die(self.line, &format!("`{}` has no Default: that of a Box with one in it is not found from here", show(t)));
        }
        if let Some(s) = self.cx.structs.get(&name).cloned() {
            let mut made = Vec::new();
            for f in &s.fields {
                let ft = self.cx.field_ty(&s.generics, &args, &f.ty);
                let ft = if is_con(&ft, "Lazy") { self.cx.exact(&ft) } else { self.cx.full(&ft) };
                made.push((self.default_of(&ft), ft));
            }
            // A default of the program's own (whose name is not settled yet) that panics takes along those before it.
            let last = made.iter().rposition(|(d, _)| d.contains('\u{1}')).filter(|_| self.destructors && self.risky.contains("default"));
            let mut held = Vec::new();
            let mut parts = Vec::new();
            for (i, ((d, ft), f)) in made.into_iter().zip(&s.fields).enumerate() {
                let mut d = d;
                if last.is_some_and(|n| i < n) && self.needs_drop(&ft) {
                    let tmp = self.temp();
                    self.on_exit(&tmp, &ft);
                    self.operands.insert(tmp.clone());
                    d = format!("({} = {})", tmp, d);
                    held.push(tmp);
                } else if last == Some(i) && !held.is_empty() {
                    d = format!("Rust.moved({}, {} = nil)", d, held.join(" = "));
                }
                parts.push(if s.shape == Shape::Named { format!("{}: {}", ident(&f.name), d) } else { d });
            }
            return format!("{}[{}]", class, parts.join(", "));
        }
        if let Some(e) = self.cx.enums.get(&name) {
            if let Some(v) = e.variants.iter().find(|v| v.is_default) {
                return format!("{}::{}", class, type_name(&v.name));
            }
        }
        die(self.line, &format!("no default value for `{}`", show(t)))
    }

    // `x.0` that is x: see `through`.
    pub fn inner_place<'a>(&self, e: &'a Expr) -> &'a Expr {
        match &e.kind {
            ExprKind::Field(x, _) if self.cx.through.contains(&e.id) => match self.exact_ty(x) {
                // Of a `r: &mut AssertUnwindSafe<T>`, `r.0` is `*r`.
                Ty::Ref(_) | Ty::RefMut(_) => Box::leak(Box::new(Expr { id: e.id, line: e.line, kind: ExprKind::Unary("*".to_string(), x.clone()) })),
                _ => self.inner_place(x),
            },
            _ => e,
        }
    }

    pub fn is_place(&self, e: &Expr) -> bool {
        let e = self.inner_place(e);
        match &e.kind {
            ExprKind::Path(p) => {
                if p.is_self() || self.variable(p).is_some() {
                    return true;
                }
                if !self.is_const(p) || self.cx.calls.get(&e.id).is_some() {
                    return false;
                }
                // `a::b::LIMIT` in one piece, for something in a module.
                let last = p.canon[p.canon.len() - 1].rsplit("::").next().and_then(|n| n.chars().next()).unwrap_or('_');
                !last.is_lowercase() && !self.is_new_each_time(p, e)
            }
            ExprKind::Field(_, _) | ExprKind::Index(_, _) => true,
            ExprKind::Unary(op, _) => op == "*",
            _ => false,
        }
    }

    // Every mention of a `const` makes a value of its own. One with a Drop shows it, and one that can change.
    pub(super) fn is_new_each_time(&self, p: &Path, e: &Expr) -> bool {
        if self.is_static(p) {
            return false;
        }
        let t = self.cx.full(&self.cx.types[e.id]);
        self.any_drop && self.has_glue(&t) || self.shifts(&t) || !self.cx.is_copy(&t) && self.can_change(&t) && !self.only_looked_at(e)
    }

    // Is there an object in this that somebody who owns it can change?
    fn can_change(&self, t: &Ty) -> bool {
        self.inside("can change", t, &|_| true, &|x| self.kind(x) == Kind::InPlace || self.cx.enums.get(&con_name(x)).is_some_and(|e| self.cx.is_user(&e.name) && e.variants.iter().any(|v| !v.fields.is_empty())))
    }

    // Is there something with a Drop in a value of this type?
    pub(super) fn has_glue(&self, t: &Ty) -> bool {
        self.inside("drop", t, &|_| true, &|x| self.cx.has_impl(x, "Drop"))
    }

    // What a mention of the constant `s` is worth: a second one of it, made without asking its `clone`.
    pub(super) fn const_value(&mut self, s: &str, t: &Ty) -> String {
        self.dup_with(s, t, if self.has_own_clone(t) { "bit_dup" } else { "deep_dup" })
    }

    // Did the program write the `clone` of this, or of something in it?
    pub(super) fn has_own_clone(&self, t: &Ty) -> bool {
        self.inside("own clone", t, &|_| true, &|x| self.cx.is_user(&con_name(x)) && self.cx.has_impl(x, "Clone"))
    }

    pub fn is_static(&self, p: &Path) -> bool {
        self.statics.contains(&p.canon[p.canon.len() - 1])
    }

    pub(super) fn is_const(&self, p: &Path) -> bool {
        self.cx.consts.contains_key(&p.canon[p.canon.len() - 1])
    }

    // `e` is about to be changed or borrowed mutably, and so is every place it is a part of.
    pub fn mark_written(&mut self, e: &Expr) {
        let mut e = e;
        while let ExprKind::Field(x, _) | ExprKind::Index(x, _) | ExprKind::Unary(_, x) = &e.kind {
            self.written.insert(e.id);
            e = x;
        }
    }

    // `f`, for a place whose own derefs are the mutable kind if something is changed through it.
    pub(super) fn as_written(&mut self, id: usize, f: &dyn Fn(&mut Gen) -> String) -> String {
        let by = self.written.contains(&id);
        let outer = std::mem::replace(&mut self.writing, by);
        let s = f(self);
        self.writing = outer;
        s
    }

    // What a `deref_mut` of the program's gives, a `&mut t`, as the `t` itself.
    pub(super) fn twin(&mut self, s: &str, c: &Callee, t: &Ty) -> String {
        let v = if self.kind(t) == Kind::Value { ".v" } else { "" };
        let name = self.name_ref(c);
        if !self.uses_me(c) {
            return format!("{}.{}{}", atom(s), name, v);
        }
        let cell = match s.strip_suffix(".v") {
            Some(cell) => cell.to_string(),
            None if is_word(&s.replace(".", "_").replace("@", "")) => format!("Rust::Ref.new({})", get_and_set(s)),
            None => format!("Rust::Cell.temp({})", s),
        };
        format!("Rust.on({}) {{ |x, me| x.{}(me) }}{}", cell, name, v)
    }

    // One step of dereferencing, in Ruby.
    pub fn step(&mut self, s: String, from: &Ty) -> String {
        match from {
            Ty::Ref(t) if self.is_placed(t) => {
                // (What std calls a Cell is no place for what is in it.)
                let n = con_name(unborrowed(t));
                let whole = ["Cell", "RefCell", "Mutex", "RwLock", "OnceCell", "OnceLock"].contains(&n.as_str()) || n.starts_with("Atomic");
                format!("Rust.deref{}({})", if is_held(t) { "_box" } else if whole { "_place" } else { "" }, s)
            }
            Ty::Ref(_) => s,
            Ty::RefMut(t) => match self.kind(t) {
                Kind::InPlace => s,
                Kind::Value => format!("{}.v", atom(&s)),
            },
            Ty::Con(n, _) if n == "Rc" || is_guard(n) || leads_on(n) || n == "Lazy" || n == "Cow" || n == "*ptr" || n == "ManuallyDrop" || n == HELD => format!("{}.v", atom(&s)),
            _ => {
                if self.writing {
                    if let Some(c) = self.cx.deref_callee(from, "deref_mut") {
                        let t = self.cx.deref_step(from).map(|t| self.cx.lent(&t)).unwrap_or(unit());
                        return self.twin(&s, &c, &t);
                    }
                }
                if let Some(c) = self.cx.deref_callee(from, "deref") {
                    let s = format!("{}.{}", atom(&s), self.name_ref(&c));
                    return match self.cx.deref_step(from) {
                        // It gives a reference, which can be a place, and what is asked for is what is there.
                        Some(t) if self.cx.low => {
                            let t = self.cx.exact(&t);
                            self.step(s, &Ty::Ref(Box::new(t)))
                        }
                        _ => s,
                    };
                }
                s
            }
        }
    }

    // From an expression of type `start` along the chain that the checker found.
    pub(super) fn follow(&mut self, s: String, start: &Expr, chain: &Vec<Ty>) -> String {
        let mut s = s;
        // Out of a Box: no step in Ruby. A chain through a T that is a `Box<P>` has both, and to a P they look the same.
        let same = |g: &Self, i: usize, from: &Ty| unboxed(&g.cx.exact(&chain[i])).is_some() && *from == g.cx.full(&chain[i + 1]);
        if self.cx.holds_boxes {
            let at = self.stops(&self.own_ty(start), chain);
            for i in 0..chain.len() - 1 {
                if at[i].1 > 0 {
                    s = format!("{}{}", atom(&s), ".v".repeat(at[i].1));
                }
                let mut from = self.cx.full(&chain[i]);
                if same(self, i, &from) {
                    continue;
                }
                while is_held(&from) {
                    from = unmark(&from).unwrap();
                }
                s = self.step(s, &from);
            }
            return s;
        }
        for i in 0..chain.len() - 1 {
            let from = self.cx.full(&chain[i]);
            if !same(self, i, &from) {
                s = self.step(s, &from);
            }
        }
        s
    }

    // What there is at each step of a chain, kept boxes included, which the checker does not always mention, and how
    // many of them are around it.
    pub(super) fn stops(&self, start: &Ty, chain: &Vec<Ty>) -> Vec<(Ty, usize)> {
        let mut out: Vec<(Ty, usize)> = Vec::new();
        for i in 0..chain.len() {
            let said = self.cx.full(&chain[i]);
            let mut t = out.last().map(|x| &x.0).unwrap_or(start).clone();
            if i > 0 {
                while is_held(&t) {
                    t = unmark(&t).unwrap();
                }
                t = self.cx.deref_step(&t).map(|t| self.cx.full(&t)).unwrap_or(said.clone());
            }
            let t = if held_layers(&said) > held_layers(&t) { said } else { t };
            let mut layers = 0;
            let mut inside = &t;
            while let Ty::Con(n, args) = inside {
                if n != HELD {
                    break;
                }
                layers += 1;
                inside = &args[0];
            }
            out.push((t, layers));
        }
        out
    }

    // Reads through every reference: what the operand of `==`, `+` or `{}` looks like.
    pub fn rv(&mut self, e: &Expr) -> String {
        let mut s = self.hold(e);
        let mut t = self.own_ty(e);
        loop {
            let next = match &t {
                Ty::Ref(x) | Ty::RefMut(x) => *x.clone(),
                Ty::Con(n, args) if is_guard(n) || leads_on(n) || n == HELD => args[0].clone(),
                _ => return s,
            };
            s = self.step(s, &t);
            t = next;
        }
    }

    // Made of literals and the names of functions and constants?
    pub fn is_constant(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Int(_, _) | ExprKind::Float(_) | ExprKind::Str(_) | ExprKind::Char(_) | ExprKind::Bool(_) | ExprKind::Path(_) => true,
            ExprKind::Ref(false, x) | ExprKind::Cast(x, _) => self.is_constant(x),
            ExprKind::Tuple(items) | ExprKind::Array(items, _) => items.iter().all(|x| self.is_constant(x)),
            ExprKind::Struct(_, fields, None) => fields.iter().all(|f| self.is_constant(&f.value)),
            _ => false,
        }
    }

    // `*b` is what is in the Box, and in Ruby that is b, even if it could be dereferenced itself.
    // Is `*e` the same thing as e to Ruby?
    pub(super) fn is_boxed(&self, e: &Expr) -> bool {
        let t = self.exact_ty(e);
        let t = if is_mark(&t, "Pin") { peel_one(&t) } else { t };
        is_mark(&t, "Box") || is_mark(&t, "AssertUnwindSafe")
    }

    // An expression that is only borrowed. If it is a fresh value somebody has to drop it later.
    pub fn hold(&mut self, e: &Expr) -> String {
        let e = self.inner_place(e);
        // A constant is a new value wherever it is mentioned, and if that has a destructor it shows.
        let made = match &e.kind {
            ExprKind::Path(p) => self.destructors && self.variable(p).is_none() && !p.is_self() && self.is_place(e) && !self.is_static(p),
            _ => false,
        };
        let made = made && { let t = self.own_ty(e); self.needs_drop(&t) };
        if self.is_place(e) && !made {
            return self.expr(e);
        }
        let t = self.own_ty(e);
        // `&Table { run: run::<T> }` lives in a static: nobody ever drops it.
        let constant = self.is_constant(e) && !self.cx.has_drop_glue(&t, 0);
        if constant || !self.needs_drop(&t) || matches!(t, Ty::Fn(_, _)) && self.is_idle_code(e.id) {
            let s = self.expr(e);
            // `&(for x in list {})`
            let s = self.unit_value(e, s);
            return if is_unit(&t) && !matches!(e.kind, ExprKind::Assign(_, _, _)) { self.pure_unit(e, s) } else { s };
        }
        if self.quiet && self.is_borrow(e) {
            self.elide = true;
            let s = self.expr(e);
            self.elide = false;
            return s;
        }
        let held = std::mem::replace(&mut self.holds, false);
        let s = self.expr(e);
        let still = !self.holds && matches!(&e.kind, ExprKind::Closure(_, _, _)) && s.starts_with("->"); // it has taken nothing along
        self.holds = self.holds || held;
        if still {
            return s;
        }
        let s = if made { self.copied(&s, &t) } else { s };
        let extended = self.extended.get(&e.id).copied();
        if extended == Some(FOREVER) {
            return s;
        }
        let tmp = self.temp();
        if let Some(depth) = extended {
            let inner = self.scopes.split_off(depth + 1);
            self.lasting.insert(tmp.clone());
            self.on_exit(&tmp, &t);
            self.scopes.extend(inner);
            self.kept = format!("({} = {})", tmp, s);
            return self.kept.clone();
        }
        self.temps.push(tmp.clone());
        self.on_exit(&tmp, &t);
        if self.cuts.iter().any(|c| c.root == e.id) {
            self.cut_temps.insert(e.id, tmp.clone());
        }
        self.kept = format!("({} = {})", tmp, s);
        self.kept.clone()
    }

    pub(super) fn is_borrow(&self, e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Method(_, name, _, _) if name == "borrow" || name == "borrow_mut" => {
                self.cx.sigs[self.cx.res[&e.id].callee.sig].owner == "RefCell"
            }
            _ => false,
        }
    }

    // The expression, coerced to what its context expects.
    pub(super) fn coerced(&mut self, e: &Expr) -> String {
        if self.cx.low {
            if let Some(Ty::Con(n, to)) = self.cx.expect.get(&e.id).map(|t| self.cx.exact(t)) {
                let have = self.exact_ty(e);
                if n == "*ptr" && !matches!(&have, Ty::Con(m, from) if m == "*ptr" && show(&from[0]) == show(&to[0])) {
                    return self.pointer_to(e, &to[0]);
                }
                if let (true, Ty::Con(m, from)) = (n == "NonNull", &have) {
                    // A `NonNull<[T; 3]>` as a `NonNull<[T]>`, or one of a trait object.
                    if n == *m && self.cx.is_unsized(&to[0]) && show(&from[0]) != show(&to[0]) {
                        let s = self.expr(e);
                        return self.retype(s, &from[0], &to[0]);
                    }
                }
            }
        }
        let s = self.expr(e);
        self.as_expected(s, e)
    }

    pub(super) fn as_expected(&mut self, s: String, e: &Expr) -> String {
        let want = match self.cx.expect.get(&e.id) {
            Some(t) if self.cx.is_plainly(&self.cx.types[e.id], t) => return s,
            Some(t) => unnamed(&self.cx.exact(t)),
            None => return s,
        };
        let s = self.called_as_object(s, e);
        // What a block ends in was made what is wanted in there.
        let within = match &e.kind {
            ExprKind::Block(b) => b.tail.as_ref().and_then(|t| self.cx.expect.get(&t.id)).map(|t| unnamed(&self.cx.exact(t))),
            _ => None,
        };
        if within.as_ref() == Some(&want) {
            return s;
        }
        let mut have = self.exact_ty(e);
        if is_dyn(&strip(&want)) || ["Future", "Iter"].contains(&con_name(&strip(&want)).as_str()) {
            // The object is one of this very type, with the Pins in it.
            have = uncovered(&self.cx.exact(&self.cx.types[e.id]));
            if is_mark(&have, "Pin") && is_mark(&self.cx.exact(&self.cx.expect[&e.id]), "Pin") {
                have = peel_one(&have);
            }
        }
        // Only `dyn Any` can tell that something is pinned, a `dyn Error + Send`, or this closure.
        let named = self.cx.exact(&self.cx.types[e.id]);
        let pinned = if con_name(&strip(&want)) == "dyn Any" { if want == strip(&want) { Some(named) } else { behind(&named) } } else { None };
        if let Some(t) = pinned.filter(|t| !is_dyn(t)).filter(|t| unnamed(t) != *t || is_mark(t, "closure") || is_mark(t, "fnitem")) {
            return self.object(&s, &t, &con("dyn Any"));
        }
        if have == want {
            return s;
        }
        if is_con(&want, "Iter") && !self.std_args.contains(&e.id) && !payload(&want).get(1).is_some_and(|x| is_con(x, "boxed")) {
            self.refuse_unseen(&have, "impl Iterator", e.line); // it goes behind an `impl Iterator`
        }
        let s = self.made_into(s, &have, &want, e.line);
        if self.own_ways && is_con(&want, "Iter") && !s.ends_with(".boxed") { self.housed(s, &have) } else { s }
    }

    fn made_into(&mut self, s: String, have: &Ty, want: &Ty, line: usize) -> String {
        if have == want {
            return s;
        }
        if let (Ty::Con(n, a), Ty::Con(m, b)) = (have, want) {
            if n == m && ["Cell", "RefCell", "UnsafeCell"].contains(&n.as_str()) {
                // A `Cell<&Circle>` as a `Cell<&dyn Shape>`: it is what is in there that becomes the object.
                let inside = self.made_into("x".to_string(), &a[0], &b[0], line);
                return if inside == "x" { s } else { format!("{}.recast {{ |x| {} }}", atom(&s), inside) };
            }
            if n == "std::BoxIn" && n == m && !is_slice(&a[0]) && is_slice(&b[0]) {
                let c = self.cx.callee(have, "into_slice", &Vec::new()).unwrap();
                return format!("{}.{}", atom(&s), self.name_ref(&c));
            }
        }
        // What goes into a Box::new is wanted as what the Box is to hold.
        let inside = matches!(want, Ty::Con(n, _) if n.starts_with("dyn "));
        if let (Some(a), Some(b)) = if inside { (Some(have.clone()), Some(want.clone())) } else { (behind(have), behind(want)) } {
            if con_name(&b) == "dyn Debug" {
                self.refuse_shapeless(&a, line);
            }
            // A Box or an Arc as a trait object: its own impl, not that of what is in it.
            let name = con_name(&b);
            let object = name.starts_with("dyn ") && !is_own(&b);
            if is_own(&a) && object && (name == "dyn Any" || self.cx.own_trait(&name[4..]) && self.cx.implements(&a, &name[4..])) {
                // (A kept Box around it is a cell with it in it; but one that goes into an `Rc::new` is itself what is in there.)
                let s = if is_held(have) && !inside { s } else { self.as_held(s, &a, Some(have).filter(|_| !inside)) };
                return self.object(&s, &a, &b);
            }
            // So is a `&mut Box<T>`, which is the cell that the Box is in: see `as_object`.
            // And a `&Box<T>`, if there is an impl for references.
            if let (Ty::Ref(x) | Ty::RefMut(x), true) = (&a, object) {
                if has_inside(x, &is_own) && self.cx.own_trait(&name[4..]) && self.cx.has_impl(&a, &name[4..]) {
                    let s = if is_held(have) { s } else { self.as_held(s, &a, Some(have).filter(|_| !inside)) };
                    return self.object(&s, &a, &b);
                }
            }
        }
        if let (true, Some(a), Some(b)) = (self.cx.low && !self.cx.holds_boxes, behind(have), behind(want)) {
            let a = if is_mark(&a, "Pin") { peel_one(&a) } else { a };
            if is_mark(&a, "Box") && !is_own(&b) && self.is_placed(&b) && peel(&a) == peel(&b) {
                self.found.want("boxes".to_string()); // the place of the Box is not that of what is in it
            }
        }
        self.coerce(s, &peel(have), &peel(want))
    }

    // How the last field of a struct changes when that is what holds something turned into a trait object.
    pub fn unsized_inside(&mut self, have: &Ty, want: &Ty) -> Option<String> {
        let (Ty::Con(n, a), Ty::Con(m, b)) = (have, want) else { return None };
        if n != m || a.is_empty() || !self.cx.is_user(n) && n != "ManuallyDrop" {
            return None;
        }
        let (from, to) = (strip(&a[a.len() - 1]), strip(&b[b.len() - 1]));
        if con_name(&to).starts_with("dyn ") && !con_name(&from).starts_with("dyn ") && con_name(&from) != "_" {
            return Some(self.coerce("x".to_string(), &from, &to));
        }
        None
    }

    // `s`, which is a `t`, as this trait object. (Where the methods are all called the same, that is `s` itself: see `boxed`.)
    pub fn object(&mut self, s: &str, t: &Ty, object: &Ty) -> String {
        let k = self.vtable(t, &object_trait(object));
        format!("\u{5}{}\u{6}{}\u{7}", k, s)
    }

    // For `Box::new(&mut n)`, or `&&mut n`, as a trait object: the cell is itself the object, and not how to get at it.
    // `by` is the type of s if that is a reference to the t: then it may be a place already.
    fn as_held(&self, s: String, t: &Ty, by: Option<&Ty>) -> String {
        let is_cell = |by: &Ty| matches!(by, Ty::Ref(_)) && self.is_placed(t);
        match behind_refs(t) {
            // (A bare one is for `boxed` to put away.)
            held if is_guard(&con_name(held)) && !matches!(peel(t), Ty::Con(_, _)) => {
                format!("Rust::Cell.temp({})", if matches!(by, Some(Ty::RefMut(_))) { format!("{}.v", atom(&s)) } else { s })
            }
            _ if matches!(by, Some(Ty::RefMut(_))) => s,
            _ if self.cx.low && !self.cell_types(t).is_empty() => if by.is_some_and(is_cell) { s } else { format!("Rust::Cell.temp({})", s) },
            _ if self.cx.low && matches!(by, Some(Ty::Ref(_))) && self.is_placed(t) => s,
            Ty::RefMut(x) if self.kind(x) == Kind::Value => format!("Rust::Cell.temp({})", s),
            t if is_held(t) => if by.is_some_and(is_cell) { s } else { format!("Rust::Cell.temp({})", s) },
            _ => s,
        }
    }

    // The part of `coerce` about trait objects: `want` is one, or leads to one.
    fn as_object(&mut self, mut s: String, have: &Ty, want: &Ty) -> String {
        self.keep_guard(have);
        if con_name(&strip(want)).ends_with("Assign") && !self.cx.is_user_trait(&con_name(&strip(want))[4..]) {
            die(self.line, &format!("a `{}` as a `{}` is not supported", show(&strip(have)), con_name(&strip(want))));
        }
        if leads_on(&con_name(&strip(want))) {
            let from = con_name(&strip(have));
            if !leads_on(&from) && !is_guard(&from) && !["Rc", "Lazy", "Cow", "ManuallyDrop"].contains(&from.as_str()) {
                die(self.line, &format!("a `{}` as a `{}` is not supported", show(&strip(have)), con_name(&strip(want))));
            }
        }
        let mut h = have.clone();
        let target = strip(want);
        if let (Ty::Ref(x), Ty::Ref(o)) = (have, want) {
            // Somebody asks where such an object is, and that is where the number is.
            if self.cx.low && self.kind(x) == Kind::Value && is_dyn(o) && self.is_linked(o) {
                self.place_type(x);
            }
        }
        let name = con_name(&target);
        let fname = con_name(have);
        if is_int(&fname) && is_signed(&fname) && ["dyn LowerHex", "dyn UpperHex", "dyn Binary", "dyn Octal"].contains(&name.as_str()) {
            return radix_view(&s, &fname, "x");
        }
        if !tells_apart() && self.cx.pinned_traits.contains(&name[4..]) && name.starts_with("dyn ") {
            finer(APART); // is it a Pin?
        }
        // What is behind the outer pointer becomes the object, and that may be a reference with an impl of
        // its own: `Box::new(&circle)`, or a `&&dyn Shape` as `&dyn Shape`.
        let object = match (have, want) {
            (Ty::Ref(x) | Ty::RefMut(x), Ty::Ref(_) | Ty::RefMut(_)) => *x.clone(),
            _ => have.clone(),
        };
        let direct = match want {
            Ty::Ref(x) | Ty::RefMut(x) => is_dyn(&peel(x)),
            _ => true,
        };
        if direct && matches!(object, Ty::Ref(_) | Ty::RefMut(_)) && self.cx.is_user_trait(&name[4..]) && self.cx.has_impl(&object, &name[4..]) {
            if object == *have || matches!(have, Ty::Ref(_)) || is_guard(&con_name(&object)) {
                s = self.as_held(s, &object, Some(have).filter(|h| **h != object));
            }
            if object != *have && matches!(have, Ty::RefMut(_)) {
                let k = self.vtable(&object, &object_trait(&target));
                self.vtables[k].force = true; // a `&mut &str` is a cell
            }
            return self.object(&s, &object, &target);
        }
        // std's `impl<W: Write> Write for &mut W` is W itself here, so the outer reference is one too many.
        while let (Ty::RefMut(x), true) = (&h, direct && matches!(want, Ty::RefMut(_))) {
            let inner = self.cx.full(x);
            if !matches!(inner, Ty::RefMut(_)) || !self.cx.forwards(&inner, &name[4..]) {
                break;
            }
            s = self.step(s, &h);
            h = inner;
        }
        let from = strip(&h);
        let fname = con_name(&from);
        if let (Some(tr), "dyn Any" | "dyn Error") = (fname.strip_prefix("dyn ").filter(|tr| self.cx.is_user_trait(tr)), name.as_str()) {
            // `shape as &dyn Any`: what was made a `dyn Shape` has to know what it is, too.
            if name == "dyn Any" || self.asks_error {
                self.found.want(format!("upcast from {}", tr));
                return format!("{}.{}", atom(&s), if name == "dyn Any" { "as_any" } else { "as_error" });
            }
        }
        if fname.starts_with("dyn ") || fname == "Iter" && !self.cx.is_user_trait(&name[4..]) {
            return s;
        }
        let trait_name = &name[4..];
        // Whatever there is has an address as itself, and its own is what a `dyn Any` or `dyn Send` is about.
        let any = trait_name == "Any" || crate::parser::AUTO.contains(&trait_name) && self.found.is_known_for_all("dyn");
        if let (Ty::Ref(x), Ty::Ref(_), true) = (have, want, any) {
            if let Ty::Ref(_) | Ty::RefMut(_) = &**x {
                return self.object(&s, x, &target); // `&"x" as &dyn Any` is a &str, not a str
            }
        }
        if let (Ty::Ref(_), Ty::Con(_, _), true) = (have, want, any) {
            // `Box::new("x")` holds a &str, not a str.
            return self.object(&s, have, &target);
        }
        if self.cx.is_user_trait(trait_name) || ["Any", "AsRef", "AsMut"].contains(&trait_name) || self.found.is_known_for_all("dyn") || (trait_name == "Error" && self.asks_error) {
            // `Box::new(&bytes[..])` as `Box<dyn Read>`: it is the reference that can be read from.
            if have != &from && !self.cx.implements(&from, trait_name) && self.cx.implements(have, trait_name) {
                return self.object(&s, have, &target);
            }
            // Auto-deref through smart pointers first: &Rc<Circle> as &dyn Shape.
            let mut cur = from.clone();
            while !any && !self.cx.implements(&cur, trait_name) {
                match self.cx.deref_step(&cur) {
                    Some(next) => {
                        s = self.step(s, &cur);
                        cur = self.cx.full(&next);
                    }
                    None => break,
                }
            }
            if con_name(&strip(&cur)).starts_with("dyn ") {
                return s; // it was one all along, inside something
            }
            let cell = matches!(&h, Ty::RefMut(x) if self.kind(x) == Kind::Value) && show(&cur) == show(&from);
            let object = self.object(&s, &strip(&cur), &target);
            if cell {
                // Of a `&mut i32`, it is a cell that is given for the object, and that has none of the i32's methods.
                let k = self.vtable(&strip(&cur), &object_trait(&target));
                self.vtables[k].force = true;
            }
            return object;
        }
        s
    }

    // `Box<Holder<Circle>>` as `Box<Holder<dyn Shape>>`. What is only lent stays as it is for its owner.
    pub fn unsized_as(&mut self, s: &str, from: &Ty, target: &Ty, by: &Ty, inside: &str) -> String {
        let mut how = match by {
            Ty::Ref(_) => ", lent: true".to_string(),
            // (If the trait object has a Debug or the like of its own, a derived one of the Holder's has to come upon it in there.)
            Ty::RefMut(_) if inside != "x" && !payload(target).last().is_some_and(|t| ["Debug", "PartialEq", "PartialOrd", "Ord", "Hash"].iter().any(|n| self.cx.has_impl(t, n))) => {
                self.found.want("tails".to_string());
                ", aside: true".to_string()
            }
            _ => String::new(),
        };
        let depth = self.cx.depth_of_tail(target);
        if depth > 0 {
            how.push_str(&format!(", depth: {}", depth));
        }
        if self.cx.low && self.found.is_known_for_all("dyn") {
            how.push_str(&format!(", real: {}", self.type_ref(from)));
        }
        let (was, class) = (self.class_ref(from), self.class_ref(target));
        if class != was {
            how.push_str(&format!(", as: {}", class));
        }
        format!("Rust.unsize({}{}) {{ |x| {} }}", s, how, inside)
    }

    pub(super) fn coerce(&mut self, s: String, have: &Ty, want: &Ty) -> String {
        if self.cx.holds_boxes && leads_to_held(have) && !leads_to_held(want) {
            // What is wanted is in the Box, which is the place of that as well.
            let owned = matches!(want, Ty::Con(_, _));
            let (mut s, mut t) = (s, have.clone());
            while let Ty::Ref(x) | Ty::RefMut(x) = &t {
                s = self.step(s, &t);
                t = *x.clone();
            }
            let inside = self.cx.full(&unmark(&t).unwrap());
            if is_dyn(&strip(want)) && !is_borrow(&inside) && !is_held(&inside) {
                let object = self.as_object(s.clone(), &inside, want);
                return if object == s { format!("{}.v", atom(&s)) } else { object };
            }
            if owned && is_con(want, "Iter") {
                // Of an `if` as a `Box<dyn Iterator>`, the type is that of one branch.
                return self.coerce(format!("Rust.deref({})", strip_parens(&s)), &inside, want);
            }
            let (s, t) = if owned { (format!("{}.v", atom(&s)), inside) } else { (s, mut_to(inside)) };
            return self.coerce(s, &t, want);
        }
        if self.cx.holds_boxes && leads_to_held(want) && !leads_to_held(have) && show(&strip(want)) == show(&strip(have)) {
            return as_key(&s, have, unborrowed(want)).unwrap(); // `map.get(&1)`, with keys that are Boxes
        }
        if let Ty::Ref(r) = have {
            // `a.cmp(b)`, where both are a `&&mut Box<dyn Tr>`
            if matches!(&**r, Ty::RefMut(x) if is_boxed_dyn(x)) && !tells_box(want) && is_dyn(&strip(want)) {
                let s = self.step(s, have);
                return self.coerce(s, r, want);
            }
        }
        if let Ty::RefMut(x) = have {
            // Of a `&mut Box<dyn Tr>`, which is where the object is, the object.
            let boxed = is_boxed_dyn(x);
            if boxed && !tells_box(want) {
                let s = self.step(s, have);
                return self.coerce(s, &mut_to(peel(x)), want);
            }
            if !boxed && matches!(want, Ty::RefMut(_)) && tells_box(want) && !tells_box(have) && is_any(&strip(want)) {
                return self.to_box(s, have);
            }
        }
        let s = self.coerce_to(s, have, want);
        // A reference to a closure, for an `F: Fn()` that ends with whoever has it. The closure does not.
        let lent = self.any_drop && matches!(want, Ty::Fn(_, _)) && matches!(have, Ty::Ref(_) | Ty::RefMut(_));
        if lent { format!("{}.method(:call)", atom(&s)) } else { s }
    }

    // From a `&mut W`, for a W that derefs to a `Box<dyn Tr>`, to a `&mut` to that.
    fn to_box(&mut self, mut s: String, have: &Ty) -> String {
        let outer = std::mem::replace(&mut self.writing, true);
        let mut h = have.clone();
        while let Some(next) = self.cx.deref_step(&h).map(|t| self.cx.lent(&t)) {
            s = self.step(s, &h);
            if is_boxed_dyn(&next) {
                s = s.strip_suffix(".v").map(|c| c.to_string()).unwrap_or(s);
                if is_con(&h, "ManuallyDrop") {
                    s.push_str(".ref_at(0)");
                }
                break;
            }
            h = next;
        }
        self.writing = outer;
        s
    }

    fn coerce_to(&mut self, s: String, have: &Ty, want: &Ty) -> String {
        let mut s = s;
        let mut h = have.clone();
        if let (Ty::Ref(x), Ty::RefMut(_)) = (have, want) {
            // Only a raw pointer can be made from a shared reference.
            self.wants_low = self.wants_low || self.kind(x) == Kind::Value;
        }
        let target = strip(want);
        let name = con_name(&target);
        if let Some(key) = as_key(&s, &strip(&h), &target).filter(|_| !self.derefs_to(&strip(&h), &name)) {
            return key;
        }
        // `Rc<RefCell<L>>` as `Rc<RefCell<dyn Listener<E>>>`: the cell is still the same one.
        // (A `Cell<Box<L>>`, which reads the same, is a case for further down.)
        let only_lent = ["Cell", "UnsafeCell"].contains(&name.as_str()) && matches!(want, Ty::Ref(_) | Ty::RefMut(_));
        let cell = if only_lent || ["Rc", "RefCell", "Mutex", "RwLock"].contains(&name.as_str()) { cell_of_object(&strip(&h), &target) } else { None };
        if let Some((a, b)) = cell {
            if self.cx.is_user_trait(&con_name(&b)[4..]) {
                let inside = if name == "Rc" { payload(&target)[0].clone() } else { target.clone() };
                let how = if is_con(&inside, "Mutex") || is_con(&inside, "RwLock") { "lock " } else if name == "Rc" { "rc " } else { "" };
                return self.object(&format!("\u{8}{}{}", how, s), &a, &b);
            }
        }
        if name == "Rc" && name == con_name(&h) {
            if let (Ty::Con(_, a), Ty::Con(_, b)) = (&strip(&h), &target) {
                if con_name(&b[0]).starts_with("dyn ") && !con_name(&a[0]).starts_with("dyn ") {
                    return format!("{}.unsize {{ |x| {} }}", atom(&s), self.object("x", &a[0], &b[0]));
                }
            }
        }
        if name.starts_with("dyn ") {
            return self.as_object(s, have, want);
        }
        let in_rc = |t: &Ty| if is_con(t, "Rc") { strip(&payload(t)[0]) } else { peel(t) };
        if let (Ty::Con(n, a), Ty::Con(m, b)) = (in_rc(&strip(&h)), in_rc(&target)) {
            // `Rc<Named<[u8; 2]>>` as `Rc<Named<[u8]>>`: the methods of the latter may be compiled for that alone.
            if n == m && self.cx.is_user(&n) && !a.is_empty() && is_con(&a[a.len() - 1], "Array") && is_slice(&b[b.len() - 1]) {
                let (was, class) = (self.class_ref(&Ty::Con(n, a)), self.class_ref(&Ty::Con(m, b)));
                return if was == class { s } else { format!("Rust.widen({}, {})", s, class) };
            }
        }
        if let Some(inside) = self.unsized_inside(&strip(&h), &target) {
            return self.unsized_as(&s, &strip(&h), &target, have, &inside);
        }
        if name == "Iter" && con_name(&h) != "Iter" {
            let text = self.to_iter(&s, &h);
            let by_next = matches!(want, Ty::RefMut(_)) && payload(&target).get(1).is_some_and(|x| is_con(x, "boxed"));
            let text = if by_next { text.replacen("Rust.range_iter(", "Rust::SteppedRange.new(", 1) } else { text };
            // A `dyn Iterator` has nothing but `next`, `nth` and `size_hint` of what is in it.
            let hidden = (self.own_ways || self.found.is_known("held closures")) && matches!(want, Ty::Con(_, _)) && payload(&target).get(1).is_some_and(|x| is_con(x, "boxed"));
            return if hidden { format!("{}.boxed", text) } else { self.housed(text, &h) };
        }
        if name == "Iter" && self.lends_iters() {
            // Whoever has a `dyn Iterator` cannot tell what it goes through, so std takes none of its shortcuts there.
            let boxed = |t: &Ty| payload(t).get(1).is_some_and(|x| is_con(x, "boxed"));
            match (&h, want) {
                (Ty::RefMut(_), Ty::Con(_, _)) => return format!("{}.lend", atom(&s)),
                (Ty::RefMut(_), Ty::RefMut(_)) if boxed(&target) && !boxed(&strip(&h)) => return format!("{}.lend", atom(&s)),
                (Ty::Con(_, _), Ty::Con(_, _)) if boxed(&target) && !boxed(&h) => return format!("{}.boxed", atom(&s)),
                _ => {}
            }
        }
        if name == "Range" && self.cx.is_user(&con_name(&h)) {
            // Somebody's own RangeBounds.
            let b: Vec<Callee> = ["start_bound", "end_bound"].iter().filter_map(|m| self.cx.callee(&strip(&h), m, &Vec::new())).collect();
            if b.len() == 2 {
                return format!("{}.then {{ |r| Tuple[r.{}, r.{}] }}", atom(&s), self.name_ref(&b[0]), self.name_ref(&b[1]));
            }
        }
        if name == "Future" && con_name(&h) != "Future" {
            // (`touch_all` leaves this to whoever makes an object of one that is made of many references.)
            let own = strip(&h);
            if let Some(c) = self.cx.callee(&own, "poll", &Vec::new()) {
                self.instance(&c);
                if self.uses_me(&c) && !self.takes_cell(&c) {
                    // An enum, whose `poll` wants the place where it is.
                    return match layers(&h) {
                        0 => format!("Rust::Placed.new(Rust::Cell.new({}))", s),
                        1 => format!("Rust::Placed.new({})", s),
                        _ => format!("Rust::Placed.new({})", self.coerce(s, &h, &mut_to(own))),
                    };
                }
            }
            return s;
        }
        // &mut T where T or &T is wanted, and deref coercion (&Rc<T> to &T, &String to &str).
        let mut rounds = 0;
        while rounds < 8 {
            rounds += 1;
            // One reference too many, as in `&mut &mut T` for a `&mut T`.
            let extra = match (&h, want) {
                (Ty::Ref(a) | Ty::RefMut(a), Ty::Ref(b) | Ty::RefMut(b)) => {
                    // (Or `&&str` for a `&str`, if the outer one knows its place.)
                    holds_mut(a) && (matches!(&**b, Ty::Con(_, _)) || layers(a) > layers(b)) || matches!(**a, Ty::Ref(_)) && layers(a) > layers(b) && self.is_placed(a)
                }
                _ => false,
            };
            let done = !extra && match (&h, want) {
                (Ty::RefMut(_), Ty::RefMut(b)) => self.arrived(&h, b) || !self.derefs_to(&h, &name),
                (Ty::Ref(a), Ty::Ref(b)) => self.arrived(a, b) || !self.derefs_to(&h, &name),
                (Ty::RefMut(_), _) => false,
                (Ty::Con(_, _), _) => self.arrived(&h, &target) || !self.derefs_to(&h, &name),
                _ => true,
            };
            if done {
                // (What `P<Box<i32>>` leads to first is the Box.)
                return if rounds > 1 && is_held(&h) && matches!(want, Ty::Con(_, _)) && !is_held(want) { format!("{}.v", atom(&s)) } else { s };
            }
            let next = match self.cx.deref_step(&h) {
                Some(n) => self.cx.full(&n),
                None => return s,
            };
            if matches!(want, Ty::Ref(_)) && self.is_placed(&next) && self.arrived(&next, &target) {
                // It is not what is there that is wanted, but where it is.
                match &h {
                    Ty::RefMut(_) => return s,
                    Ty::Con(_, _) => {
                        let ty = self.type_ref(&next);
                        return format!("{}.cell", self.behind(s, &h, &next, &ty, false));
                    }
                    _ => {}
                }
            }
            if let (Ty::Con(n, _), Ty::RefMut(b), Ty::Ref(_)) = (&h, want, &next) {
                if **b == next && self.cx.is_user(n) {
                    // `&mut p` for a `&mut &str`: the place that the `deref_mut` of it gives.
                    let outer = std::mem::replace(&mut self.writing, true);
                    let s = self.step(s, &h);
                    self.writing = outer;
                    return s.strip_suffix(".v").map(|c| c.to_string()).unwrap_or(s);
                }
            }
            let outer = std::mem::replace(&mut self.writing, matches!(want, Ty::RefMut(_)));
            let own = matches!(&h, Ty::Con(n, _) if self.cx.is_user(n) || is_guard(n) || ["ManuallyDrop", "Lazy"].contains(&n.as_str()));
            s = self.step(s, &h);
            // (Of a `&mut` or kept Box in there, what it leads to, unless that itself is to be changed.)
            let led = matches!(next, Ty::RefMut(_)) && !matches!(want, Ty::RefMut(b) if matches!(**b, Ty::RefMut(_))) || is_held(&next) && !leads_to_held(want);
            if own && self.writing && !led && self.kind(&strip(&next)) == Kind::Value {
                // The cell itself is what is wanted.
                s = s.strip_suffix(".v").map(|c| c.to_string()).unwrap_or(s);
                if is_con(&h, "ManuallyDrop") {
                    s.push_str(".ref_at(0)"); // a struct around it, in Ruby
                }
            }
            self.writing = outer;
            h = match (&h, next) {
                (_, Ty::Ref(x)) => ref_to(*x),
                (_, Ty::RefMut(x)) => Ty::RefMut(x),
                (Ty::Ref(_), n) => ref_to(n),
                (_, n) => n,
            };
            if self.cx.holds_boxes && leads_to_held(&h) && !leads_to_held(want) {
                return self.coerce(s, &h, want); // `&Rc<Box<i32>>` as `&i32`: the Box is one more step
            }
            if let Ty::Ref(x) = &h {
                if let Ty::Con(_, _) = &**x {
                    if self.arrived(x, &target) {
                        return s;
                    }
                    h = *x.clone();
                }
            }
        }
        s
    }

    // `vec![Metres(1)] == [Feet(3)]`: how one of these compares with one of those. None if the two lists hold
    // the same type, which Ruby's own `==` is for.
    pub(super) fn items_eq(&mut self, a: &Ty, b: &Ty) -> Option<String> {
        let item = |t: &Ty| match strip(t) {
            Ty::Con(n, args) if ["Vec", "Array", "VecDeque"].contains(&n.as_str()) => Some(args[0].clone()),
            _ => None,
        };
        let (x, y) = (item(a)?, item(b)?);
        self.differ(&x, &y)
    }

    // If only the program knows how to compare an `x` with a `y`: a closure that asks it.
    pub(super) fn differ(&mut self, x: &Ty, y: &Ty) -> Option<String> {
        if self.eq_by_ref {
            let (x, y) = (self.cx.full(x), self.cx.full(y));
            if show(&x) == show(&y) {
                return None;
            }
            // `impl PartialEq<Dog> for &Dog`, or what std has: a `&A` is compared with a `&B` as an A is with a B.
            if self.cx.select(&x, "PartialEq", &vec![y.clone()], "eq").is_some_and(|i| self.cx.sigs[i].user) {
                let c = self.cx.callee_in(&x, &con1("PartialEq", y), "eq")?;
                return Some(format!("->(a, b) {{ {} }}", self.call_sig(&c, "a", &vec!["b".to_string()], &con("bool"))));
            }
            if let (Ty::Ref(x) | Ty::RefMut(x), Ty::Ref(y) | Ty::RefMut(y)) = (&x, &y) {
                return self.differ(x, y);
            }
        }
        let (x, y) = (strip(x), strip(y));
        if show(&x) == show(&y) {
            return None;
        }
        if let Some(inner) = self.items_eq(&x, &y) {
            return Some(format!("->(a, b) {{ Rust.same_items?(a, b, {}) }}", inner));
        }
        let c = self.cx.callee(&x, "eq", &vec![y.clone()])?;
        let fits = self.cx.matches(&strip(&self.cx.sigs[c.sig].params[0]), &y, &mut HashMap::new());
        if !fits { None } else { Some(format!("->(a, b) {{ {} }}", self.call_sig(&c, "a", &vec!["b".to_string()], &con("bool")))) }
    }

    // Is a `have` what is wanted? A `W<W<u8>>` is not a `W<u8>`, if it only leads to one.
    pub(super) fn arrived(&self, have: &Ty, want: &Ty) -> bool {
        let (mut cur, want) = (strip(have), strip(want));
        if con_name(&cur) != con_name(&want) {
            return false;
        }
        if show(&cur) == show(&want) {
            return true;
        }
        for _ in 0..8 {
            match self.cx.deref_step(&cur) {
                Some(n) => cur = strip(&self.cx.full(&n)),
                None => return true,
            }
            if show(&cur) == show(&want) {
                return false;
            }
        }
        true
    }

    pub(super) fn derefs_to(&self, t: &Ty, name: &str) -> bool {
        let mut cur = t.clone();
        for _ in 0..8 {
            let have = con_name(&cur);
            if have == name || have == "String" && name == "str" || have == "Array" && name == "Vec" {
                return true;
            }
            match self.cx.deref_step(&strip(&cur)) {
                Some(n) => cur = self.cx.full(&n),
                None => return false,
            }
        }
        false
    }

    // An iterator that does something its own way which `method` of std's goes by, or that somebody might ask for who only knows
    // it as an `impl Iterator`: Ruby would do it as std does.
    pub(super) fn refuse_unseen(&self, t: &Ty, through: &str, line: usize) {
        let method = Some(through).filter(|m| !["impl Iterator", "by_ref"].contains(m));
        if !matches!(t, Ty::Con(_, _)) || is_own(t) {
            return; // who has that goes by `next`
        }
        if method.is_none() && !self.unseen_ways.is_empty() && self.cx.is_user(&con_name(t)) {
            payload(t).iter().for_each(|x| self.refuse_unseen(x, through, line)); // which it may hand on to
        }
        let Some((own, _)) = self.unseen_ways.get(&con_name(t)).and_then(|list| list.iter().find(|(own, by)| method.map_or(true, |m| m == by && own != by))) else { return };
        die(line, &format!("Flame Fusion does not know how to go by the `{}` that `{}` has of its own through `{}`", own, show(t), through))
    }

    // A Box of one of the program's iterators hands on little of what that does its own way.
    pub(super) fn housed(&self, text: String, exact: &Ty) -> String {
        let of_box = self.own_ways && unboxed(exact).is_some_and(|x| self.cx.has_impl(&x, "Iterator"));
        if of_box { format!("{}.housed", text) } else { text }
    }

    // `*b` of such a Box is the iterator itself.
    pub fn unhoused(&self, text: String, e: &Expr) -> String {
        let known = self.own_ways || self.found.is_known("held closures");
        if known && !text.ends_with(".unhoused") && is_con(&self.own_ty(e), "Iter") { format!("{}.unhoused", atom(&text)) } else { text }
    }

    pub(super) fn to_iter(&mut self, s: &str, t: &Ty) -> String {
        let text = self.into_items(s, t);
        if self.found.is_known_for_all("iterators") && ["Vec", "Array"].contains(&con_name(t).as_str()) {
            return format!("{}.called(\"{}\")", atom(&text), iter_name("Vec", "iter", t).unwrap_or("Iter"));
        }
        text
    }

    // `into_iter()` of a collection whose memory whoever collects it again may use.
    pub(super) fn owned_iter(&mut self, s: &str, t: &Ty) -> String {
        let (size, align) = self.bytes_of(&payload(t)[0]);
        match con_name(t).as_str() {
            "VecDeque" => format!("Rust::DequeIter.new({}, {}, {})", s, size, align),
            "BinaryHeap" => format!("Rust::HeapIter.new({}.a, {}, {})", atom(s), size, align),
            _ => format!("Rust::VecIter.new({}, {}, {})", s, size, align),
        }
    }

    pub(super) fn into_items(&mut self, s: &str, t: &Ty) -> String {
        let own = strip(t);
        let n = con_name(&own);
        if let (true, "Vec" | "VecDeque" | "BinaryHeap", Ty::Con(_, a)) = (self.asks_capacity, n.as_str(), t) {
            let made = self.owned_iter(s, t);
            return self.owning(made, &con1("Iter", a[0].clone()));
        }
        if self.cx.is_user(&n) {
            if self.cx.has_impl(&own, "Iterator") || self.cx.only_by_mut(t) {
                let items = self.cx.item_of(t).map(|x| self.cx.full(&x));
                // (What takes a `&mut self` there has a reference to a reference.)
                let text = if self.cx.only_by_mut(t) { format!("Rust.iter_cell(Rust::Cell.temp({}))", s) } else { format!("Rust.iter({})", s) };
                if (self.own_ways || self.any_drop) && !self.cx.only_by_mut(t) && !matches!(t, Ty::Con(_, _)) {
                    let text = format!("{}.lend", text);
                    return match items { Some(x) => self.owning(text, &con1("Iter", x)), _ => text };
                }
                return match items { Some(x) if matches!(t, Ty::Con(_, _)) => self.owning(text, &con1("Iter", x)), _ => text };
            }
            for x in [t.clone(), own] {
                if let Some(c) = self.cx.callee(&x, "into_iter", &Vec::new()) {
                    let sig = &self.cx.sigs[c.sig];
                    let ret = self.cx.full(&subst(&sig.ret, &HashMap::new()));
                    let name = self.name_ref(&c);
                    let out = if self.takes_cell(&c) { format!("Rust.on({}) {{ |x, me| x.{}(me) }}", s, name) } else { format!("{}.{}", atom(s), name) };
                    return if con_name(&ret) == "Iter" || con_name(&ret) == "_" { out } else { format!("Rust.iter({})", out) };
                }
            }
        }
        if n == "Iter" {
            return s.to_string();
        }
        if n.starts_with("dyn ") {
            // (Of a `dyn Tr` that is an Iterator, too, only `next`, `nth` and `size_hint` can be reached, as of a `dyn Iterator`.)
            return format!("Rust.iter({}){}", s, if self.lends_iters() { ".boxed" } else { "" });
        }
        if n == "Rc" {
            return format!("{}.v.iter", atom(s));
        }
        if let Ty::RefMut(inner) = t {
            if self.steps_in_place(inner) {
                return self.iter_cell(s, inner);
            }
            let item = payload(inner);
            if !item.is_empty() {
                let yields = if n == "HashMap" || n == "BTreeMap" { &item[1] } else { &item[0] };
                let suffix = if self.kind(yields) == Kind::InPlace { "" } else { "_ref" };
                return format!("{}.iter_mut{}", atom(s), suffix);
            }
        }
        if let (Ty::Ref(inner), true) = (t, self.cx.low && ["Vec", "Array", "VecDeque"].contains(&n.as_str())) {
            // As `x.iter()` would do it: these references may have to know their place.
            let item = payload(inner)[0].clone();
            if self.is_placed(&item) && self.kind(&item) != Kind::InPlace {
                return format!("{}.iter_mut_ref", atom(s));
            }
            return format!("{}.iter", atom(&self.linked_items(s.to_string(), Some(ref_to(item)))));
        }
        // An error is dropped as soon as one goes through a Result: what is left of it is `self.ok()`.
        let tidied = self.drops_error(t);
        let kept = if tidied { self.tidy_result(s, t) } else { s.to_string() };
        let s = kept.as_str();
        let owned = match t {
            Ty::Con(_, _) => self.needs_drop(t),
            _ => false,
        };
        if owned && n == "Receiver" {
            return format!("{}.into_iter", atom(s));
        }
        if owned {
            let item = self.cx.item_of(t).map(|i| self.cx.full(&i)).unwrap_or(unit());
            let room = if self.destructors { self.whose_room(t) } else { String::new() };
            let items = con1("Iter", item);
            let text = self.keeping(format!("{}.{}{}", atom(s), self.leaving(t), room), &items, t);
            return self.owning(text, &items);
        }
        let text = format!("{}.{}{}", atom(s), self.leaving(t), self.limit(&atom(s), &strip(t)));
        if matches!(t, Ty::Con(_, _)) && ["Vec", "Array", "VecDeque", "LinkedList", "BinaryHeap", "Option", "Result"].contains(&n.as_str()) { self.keeping(text, &con1("Iter", payload(t)[0].clone()), t) } else { text }
    }

    // Ruby keeps frozen copies of the Strings in a Hash or a Set; those that leave it for good must not be.
    pub(super) fn leaving(&self, t: &Ty) -> &str {
        let key = match t {
            Ty::Con(n, args) if n == "HashMap" || n == "HashSet" => con_name(&args[0]),
            _ => String::new(),
        };
        if key == "String" || key == "str" { "into_iter" } else { "iter" }
    }

    // Whether it matters that an iterator is only borrowed: whoever gets it could drop it, take the memory of its Vec,
    // or, if it is zipped, leave it where it is.
    pub(super) fn lends_iters(&self) -> bool {
        self.any_drop || self.asks_capacity || self.numbers || self.own_ways
    }

    // `(250u8..).iter` has to panic after 254. Nobody counts from a small number to the end of a wider
    // type, but `nth` and its like may jump there.
    pub(super) fn limit(&self, s: &str, t: &Ty) -> String {
        if con_name(t) == "Range" && ["i128", "u128"].contains(&con_name(&payload(t)[0]).as_str()) {
            return ".wide".to_string();
        }
        let n = if con_name(t) == "RangeFrom" { payload(t)[0].clone() } else { unit() };
        let n = if is_nonzero(&n) { payload(&n)[0].clone() } else { n };
        let n = con_name(&n);
        if !is_int(&n) {
            return String::new();
        }
        let digits = s.strip_prefix('(').and_then(|s| s.strip_suffix("..)")).unwrap_or("");
        let small = !digits.is_empty() && digits.len() < 9 && digits.chars().all(|c| c.is_ascii_digit());
        if small && int_bits(&n) > 16 && !self.leaps { String::new() } else { format!("(:{}{})", n, if self.unchecked { ", true" } else { "" }) }
    }

    // Brings a number back into its type: `x.i32` panics if it does not fit, `x.as_i32` wraps around.
    pub(super) fn fitted(&self, n: &str) -> String {
        if self.unchecked { format!("as_{}", n) } else { n.to_string() }
    }

    // A by-value use. Copies are copied; anything that will be dropped is moved for real.
    pub fn val(&mut self, e: &Expr) -> String {
        self.hand_on_self(e);
        self.asks_where(e);
        if let Some((id, map, borrow)) = self.borrowed_key.clone() {
            if id == e.id {
                self.borrowed_key = None;
                let s = self.val(e);
                return format!("Rust.stored({}, {}) {{ |k| k.{} }}", map, s, borrow);
            }
        }
        let s = self.val_or_junk(e);
        let s = match &e.kind { ExprKind::Unary(op, inner) if op == "*" && self.is_boxed(inner) => self.unhoused(s, e), _ => s };
        self.unit_value(e, s)
    }

    // `map["name"]` where the keys are a type of the program's own with `impl Borrow<str>`: neither
    // their hash nor their order means anything to a Ruby string. The name of `borrow`, if so.
    pub(super) fn key_view(&mut self, map: &Ty, key: &Expr) -> Option<String> {
        let map = strip(&self.cx.full(map));
        if !["HashMap", "BTreeMap", "HashSet", "BTreeSet"].contains(&con_name(&map).as_str()) {
            return None;
        }
        let k = payload(&map).first().cloned()?;
        let q = strip(&self.own_ty(key));
        if !self.cx.is_user(&con_name(&k)) || !self.cx.has_impl(&k, "Borrow") || q == k {
            return None;
        }
        let id = self.cx.select(&k, "Borrow", &vec![q], "borrow")?;
        let c = self.cx.callee_at(id, &k);
        Some(self.name_ref(&c))
    }

    // The `borrow` of what is in this list, if the program wrote it and it makes text or slices.
    pub(super) fn lender(&mut self, list: &Ty) -> Option<String> {
        let item = strip(&self.cx.full(payload(list).first()?));
        let lent = self.cx.lends_text(&item)?;
        let id = self.cx.select(&item, "Borrow", &vec![lent], "borrow")?;
        let c = self.cx.callee_at(id, &item);
        Some(self.name_ref(&c))
    }

    // Which `extend` each part of a tuple has, if the program wrote any of them.
    pub(super) fn extenders(&mut self, to: &Ty, item: &Ty) -> Option<String> {
        if con_name(to) == "tuple" {
            let (parts, items) = (payload(to), payload(item));
            let hows: Vec<Option<String>> = parts.iter().zip(&items).map(|(p, i)| self.extenders(&strip(p), i)).collect();
            if hows.iter().all(|h| h.is_none()) {
                return None;
            }
            let hows: Vec<String> = hows.into_iter().map(|h| h.unwrap_or("nil".to_string())).collect();
            return Some(format!("[{}]", hows.join(", ")));
        }
        if let Some(add) = self.adder(to) {
            return Some(format!("->(m, x) {{ m{}(x) }}", add));
        }
        if !self.cx.is_user(&con_name(to)) {
            return None;
        }
        let c = self.cx.callee(to, "extend", &vec![con1("Iter", item.clone())])?;
        Some(format!(":{}", self.name_ref(&c)))
    }

    // Calls that return () leave something else behind in Ruby.
    pub(super) fn unit_value(&mut self, e: &Expr, s: String) -> String {
        let junk = match &e.kind {
            ExprKind::Method(_, _, _, _) if self.gives_unit(e) => {
                let sig = &self.cx.sigs[self.cx.res[&e.id].callee.sig];
                sig.user || is_unit(&sig.ret)
            }
            ExprKind::Call(_, _) => self.gives_unit(e),
            ExprKind::Assign(_, _, _) => self.standing != e.id,
            _ => false,
        };
        // (A `Box<()>` was made of a nil already, or is a trait object by now.)
        if junk && !is_mark(&self.exact_ty(e), "Box") { format!("({}; nil)", s) } else { s }
    }

    pub(super) fn val_or_junk(&mut self, e: &Expr) -> String {
        if self.boxes_value(e) {
            self.box_moves(e);
        }
        if self.is_place(e) {
            let t = self.own_ty(e);
            if self.is_copy_object(&t) && !is_mark(&self.exact_ty(e), "Box") {
                if self.lent.remove(&e.id) {
                    return self.coerced(e);
                }
                // It is copied first, and that becomes the trait object.
                let object = self.cx.expect.get(&e.id).is_some_and(|t| is_dyn(&self.cx.full(t)));
                let s = if object { self.expr(e) } else { self.coerced(e) };
                let mut copy = if self.is_last_use(e) { s.clone() } else { self.copied(&s, &t) };
                // `*p`, which nobody is going to look at where it is
                if let (true, ExprKind::Unary(op, p), Some(at)) = (self.cx.low, &e.kind, s.strip_suffix(".v")) {
                    if op == "*" && con_name(&self.exact_ty(p)) == "*ptr" && crate::options::copied_from(&copy) == Some(s.as_str()) {
                        copy = format!("{}.read", at);
                    }
                }
                return if object { self.as_expected(copy, e) } else { copy };
            }
            if let ExprKind::Path(p) = &e.kind {
                let local = p.is_self() || self.variable(p).is_some();
                if !local {
                    let s = self.coerced(e);
                    let fresh = match &t {
                        Ty::Con(_, _) => self.kind(&t) == Kind::InPlace,
                        _ => false,
                    };
                    return if fresh { self.const_value(&s, &t) } else { s };
                }
            }
            if self.leaves(e.id, self.cx.meant.get(&e.id).copied()) && self.can_leave(&self.exact_ty(e)) {
                let n = self.expr(e);
                return self.as_expected(vacate(&n, &t), e);
            }
            let idle = matches!(t, Ty::Fn(_, _)) && self.is_idle_code(e.id);
            if let (Ty::Fn(_, _), ExprKind::Path(_), false) = (&t, &e.kind, !idle && self.needs_drop(&t)) {
                // If this is not the last time it is used, it is a copy.
                let s = self.coerced(e);
                if self.stateless.contains(&s) {
                    return s;
                }
                self.clones_code = self.clones_code || !self.loops.is_empty();
                self.given.entry(s.clone()).or_insert(e.id);
                return if self.found.is_known("closures") { format!("{}.copy", atom(&s)) } else { s };
            }
            // `F: Fn() + Copy` stays where it is, whatever it stands for this time.
            let promised = self.cx.tag_of(&self.cx.types[e.id]).is_some_and(|tag| self.cx.promises(&tag).iter().any(|b| is_con(b, "Copy")));
            if !idle && self.needs_drop(&t) && !promised {
                if let (true, ExprKind::Path(p)) = (carries_code(&t), &e.kind) {
                    // This may be a copy, too. Then the variable is used again.
                    let n = self.expr(e);
                    if self.stateless.contains(&n) {
                        return self.as_expected(n, e);
                    }
                    self.reused = self.reused || !self.loops.is_empty();
                    self.given.entry(n.clone()).or_insert(e.id);
                    if self.found.is_known("copied closures") && !p.is_self() {
                        self.clones_code = true;
                        return self.as_expected(format!("Rust.handed({}) {{ {} = nil }}", n, n), e);
                    }
                }
                let s = self.move_out(e);
                return self.as_expected(s, e);
            }
        } else if let ExprKind::Path(p) = &e.kind {
            // `Block::NONE`: a new one each time, too.
            let shouts = p.segs.len() > 1 && p.segs[p.segs.len() - 1].starts_with(|c: char| c.is_uppercase());
            if shouts && self.cx.calls.get(&e.id).is_none() && self.cx.ctor(&p.canon).is_none() {
                let t = self.own_ty(e);
                let s = self.coerced(e);
                let whole = matches!(&t, Ty::Con(_, _)) && self.kind(&t) == Kind::InPlace && con_name(&t) != "str";
                return if whole { self.copied(&s, &t) } else { s };
            }
        }
        self.coerced(e)
    }

    pub(super) fn move_out(&mut self, e: &Expr) -> String {
        let s = self.moved_out(e);
        self.noted(e, s)
    }

    // The value `s`, which something of the place `e` has been moved out for.
    pub(super) fn noted(&self, e: &Expr, s: String) -> String {
        if self.unseen.is_empty() {
            return s;
        }
        let mut root = e;
        while let ExprKind::Field(x, _) | ExprKind::Unary(_, x) = &root.kind {
            root = x;
        }
        let notes = self.moves_at(root.id, None);
        if notes.is_empty() { s } else { format!("({}; {})", notes.join("; "), s) }
    }

    fn moved_out(&mut self, e: &Expr) -> String {
        if is_mark(&self.exact_ty(e), "fnptr") {
            return self.expr(e); // a copy
        }
        let e = self.inner_place(e);
        match &e.kind {
            ExprKind::Path(p) => {
                let n = self.expr(e);
                // (A constant stays, and what is moved is a new one.)
                let constant = !p.is_self() && self.variable(p).is_none();
                let t = self.exact_ty(e);
                if n == "self" || constant {
                    n
                } else if self.leaves(e.id, self.cx.meant.get(&e.id).copied()) && self.can_leave(&t) {
                    vacate(&n, &t)
                } else {
                    format!("Rust.moved({}, {} = nil)", n, n)
                }
            }
            ExprKind::Unary(_, inner) => match self.own_ty(inner) {
                Ty::Ref(_) | Ty::RefMut(_) => self.expr(e),
                t if is_held(&t) => format!("{}.move_out(0)", atom(&self.hold(inner))), // the Box stays, and can be filled again
                t if is_con(&t, "std::BoxIn") => {
                    let c = self.cx.callee(&t, "take_out", &Vec::new()).unwrap(); // the memory goes later
                    format!("{}.{}", atom(&self.hold(inner)), self.name_ref(&c))
                }
                _ => self.moved_out(inner),
            },
            ExprKind::Field(base, name) => {
                let s = self.base(base, e.id);
                format!("{}.move_out({})", atom(&s), field_key(name))
            }
            _ => self.expr(e),
        }
    }

    // This Box goes somewhere else, or something else comes in its place.
    pub fn box_moves(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Path(p) if p.segs.len() == 1 && self.variable(p).is_some() => {
                let n = self.expr(e);
                self.box_seen(&n, Seen::Moved);
            }
            ExprKind::Field(_, name) => self.box_seen(&format!(".{}", name), Seen::Moved),
            _ => {}
        }
    }

    pub(super) fn drop_mark(&self) -> usize {
        self.scopes.last().map(|s| s.drops.len()).unwrap_or(0)
    }

    pub(super) fn vals(&mut self, es: &Vec<Expr>) -> Vec<String> {
        let mark = self.drop_mark();
        let mut out = Vec::new();
        for e in es {
            out.push(self.kept_val(e));
        }
        self.guarded(&es.iter().collect(), out, mark)
    }

    // Where this expression ends, so do its temporaries: a condition, one side of `&&`, the body of a closure, since 2024 the end of a block.
    pub(super) fn ends_here(&mut self, e: &Expr) {
        if !self.destructors {
            return;
        }
        match &e.kind {
            ExprKind::Tuple(items) | ExprKind::Array(items, false) => self.ends.extend(items.iter().map(|x| x.id)),
            ExprKind::Call(_, args) => self.ends.extend(args.iter().map(|x| x.id)),
            ExprKind::Method(recv, _, _, args) => self.ends.extend(std::iter::once(&**recv).chain(args).map(|x| x.id)),
            ExprKind::Struct(_, fields, base) => self.ends.extend(fields.iter().map(|f| f.value.id).chain(base.iter().map(|x| x.id))),
            ExprKind::Binary(_, a, b) => self.ends.extend([a.id, b.id]),
            _ => {}
        }
    }

    // Operands that are evaluated one by one. If a later one panics or returns, those that are
    // already there have to be dropped, so until the last has been evaluated they stay in variables.
    // `mark` is how many things there were to drop before the first of them was looked at.
    pub(super) fn guarded(&mut self, es: &Vec<&Expr>, texts: Vec<String>, mark: usize) -> Vec<String> {
        let mut texts = texts;
        if !self.any_drop || es.len() < 2 {
            return texts; // nothing has to wait for another
        }
        let last = match es.iter().rposition(|e| may_quit(e, &self.risky)) {
            Some(i) => i,
            None => return texts,
        };
        let mut held = Vec::new();
        for i in 0..last {
            let t = self.own_ty(es[i]);
            if (matches!(t, Ty::Con(_, _)) || matches!(t, Ty::Fn(_, _)) && !self.is_idle_code(es[i].id)) && self.needs_drop(&t) {
                let tmp = self.temp();
                self.on_exit(&tmp, &t);
                texts[i] = format!("({} = {})", tmp, texts[i]);
                self.operands.insert(tmp.clone());
                held.push((es[i].id, tmp));
            }
        }
        if !held.is_empty() {
            // What waits inside of the operands goes first, then these, and then what only lives as long as the statement.
            let at = self.scopes.len() - 1;
            let drops = &mut self.scopes[at].drops;
            let n = drops.len() - held.len();
            let mine = drops.split_off(n);
            let (mut borrowed, inner): (Vec<String>, Vec<String>) = drops.split_off(mark.min(n)).into_iter().partition(|d| self.temps.contains(d) || self.lasting.contains(d));
            if self.ends.contains(&es[last].id) {
                // Unless the statement is no more than this: then what an operand has borrowed goes right after it.
                let mut order = Vec::new();
                for (e, text) in es.iter().zip(&texts) {
                    let (its, rest): (Vec<String>, Vec<String>) = borrowed.into_iter().partition(|d| text.contains(&format!("({} = ", d)) && !mine.contains(d));
                    order.extend(its);
                    order.extend(held.iter().filter(|(id, _)| *id == e.id).map(|(_, tmp)| tmp.clone()));
                    borrowed = rest;
                }
                drops.extend(borrowed);
                drops.extend(order);
            } else {
                drops.extend(borrowed);
                drops.extend(mine);
            }
            let held: Vec<String> = held.into_iter().map(|(_, tmp)| tmp).collect();
            drops.extend(inner);
            texts[last] = format!("Rust.moved({}, {} = nil)", texts[last], held.join(" = "));
        }
        texts
    }

    // A value that somebody will look at again, even if it is only `()`.
    pub(super) fn kept_val(&mut self, e: &Expr) -> String {
        if let Some((_, tmp)) = self.waiting.take_if(|w| w.0 == e.id) {
            return format!("Rust.moved({}, {} = nil)", self.kept_val(e), tmp);
        }
        let s = self.val(e);
        if self.offered.contains(&e.id) {
            let (t, tmp) = (self.own_ty(e), self.temp());
            self.on_exit(&tmp, &t);
            self.held.push(tmp.clone());
            self.operands.insert(tmp.clone());
            return format!("({} = {})", tmp, s);
        }
        self.pure_unit(e, s)
    }

    pub(super) fn pure_unit(&self, e: &Expr, s: String) -> String {
        if !self.is_hollow(e) || s == "nil" { s } else if s.contains('\n') { format!("begin\n{}\n  nil\nend", indent(&s)) } else { format!("({}; nil)", s) }
    }

    // The owner of a field, an index or a call, dereferenced as far as the checker had to go.
    pub fn base(&mut self, e: &Expr, at: usize) -> String {
        let s = self.hold(e);
        match self.cx.chains.get(&at).cloned() {
            Some(chain) => self.as_written(at, &|g| g.follow(s.clone(), e, &chain)),
            None => s,
        }
    }
}

fn tells_box(t: &Ty) -> bool {
    match t {
        Ty::Ref(x) | Ty::RefMut(x) => tells_box(x),
        _ => is_boxed_dyn(t),
    }
}
