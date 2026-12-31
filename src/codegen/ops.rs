// Operators, casts, and `From`, `Into` and `?`.
use super::*;

pub fn is_comparison(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Binary(op, _, _) => compares(op),
        _ => false,
    }
}

// Comparisons that get NaN right wherever it is.
pub(super) fn float_test(op: &str) -> &'static str {
    match op {
        "==" => "eq",
        "!=" => "ne",
        "<" => "lt?",
        "<=" => "le?",
        ">" => "gt?",
        _ => "ge?",
    }
}

pub(super) fn wrap_err(t: &Ty, err: &str) -> String {
    match t {
        Ty::Con(n, args) if n == "Poll" => format!("Rust::Poll::Ready[{}]", wrap_err(&args[0], err)),
        Ty::Con(n, args) if n == "Option" => format!("Some[{}]", wrap_err(&args[0], err)),
        _ => err.to_string(),
    }
}

// The integers that describe a float type.
pub fn float_limit(single: bool, name: &str) -> &'static str {
    let (f32s, f64s) = match name {
        "RADIX" => ("2", "2"),
        "MANTISSA_DIGITS" => ("24", "53"),
        "DIGITS" => ("6", "15"),
        "MIN_EXP" => ("-125", "-1021"),
        "MAX_EXP" => ("128", "1024"),
        "MIN_10_EXP" => ("-37", "-307"),
        "MAX_10_EXP" => ("38", "308"),
        _ => ("", ""),
    };
    if single { f32s } else { f64s }
}

pub fn float_const(single: bool, name: &str) -> &'static str {
    match name {
        "MAX" => if single { "3.4028234663852886e38" } else { "Float::MAX" },
        "MIN" => if single { "-3.4028234663852886e38" } else { "-Float::MAX" },
        "EPSILON" => if single { "1.1920928955078125e-7" } else { "Float::EPSILON" },
        "MIN_POSITIVE" => if single { "1.1754943508222875e-38" } else { "Float::MIN" },
        "INFINITY" => "Float::INFINITY",
        "NEG_INFINITY" => "-Float::INFINITY",
        "NAN" => "Float::NAN",
        "PI" => "Math::PI",
        "E" => "Math::E",
        "TAU" => "(2.0 * Math::PI)",
        "FRAC_PI_2" => "(Math::PI / 2.0)",
        "FRAC_PI_3" => "1.0471975511965979",
        "FRAC_PI_4" => "(Math::PI / 4.0)",
        "FRAC_PI_6" => "0.5235987755982989",
        "FRAC_PI_8" => "(Math::PI / 8.0)",
        "SQRT_2" => "Math.sqrt(2.0)",
        "FRAC_1_SQRT_2" => "0.7071067811865476",
        "FRAC_1_PI" => "0.3183098861837907",
        "FRAC_2_PI" => "0.6366197723675814",
        "FRAC_2_SQRT_PI" => "1.1283791670955126",
        "GOLDEN_RATIO" => "1.618033988749895",
        "EULER_GAMMA" => "0.5772156649015329",
        "LN_2" => "0.6931471805599453",
        "LN_10" => "2.302585092994046",
        "LOG2_E" => "1.4426950408889634",
        "LOG10_E" => "0.4342944819032518",
        "LOG2_10" => "3.321928094887362",
        "LOG10_2" => "0.3010299956639812",
        _ => "",
    }
}

// What is left of a number in a type that is too small for it.
pub(super) fn wrapped(v: u128, n: &str) -> String {
    let bits = int_bits(n);
    let v = if bits < 128 { v & ((1 << bits) - 1) } else { v };
    if is_signed(n) && v >> (bits - 1) == 1 { format!("-{}", if bits < 128 { (1 << bits) - v } else { (!v).wrapping_add(1) }) } else { v.to_string() }
}

impl Gen {
    pub(super) fn arith(&mut self, op: &str, a: &str, b: &str, t: &Ty) -> String {
        self.arith_of(op, a, b, t, false)
    }

    // `safe`: this always fits.
    pub(super) fn arith_of(&mut self, op: &str, a: &str, b: &str, t: &Ty, safe: bool) -> String {
        let n = con_name(t);
        if safe {
            return format!("{} {} {}", atom(a), op, atom(b));
        }
        let site = self.sites.plant();
        let plain = format!("{} {} {}", atom(a), op, atom(b));
        let small = is_digits(b) && b.len() < 3;
        if is_int(&n) {
            return match op {
                "+" | "-" | "*" => format!("({}){}.{}", plain, site, self.fitted(&n)),
                "/" if is_signed(&n) => if small { format!("{}{}.tdiv({})", atom(a), site, b) } else { format!("{}{}.tdiv({}){}.{}", atom(a), site, b, site, n) },
                "%" if is_signed(&n) => if small && b != "0" { format!("{}{}.remainder({})", atom(a), site, b) } else { format!("{}{}.trem({}, :{})", atom(a), site, b, n) },
                "<<" if small && b.parse::<u32>().unwrap() < int_bits(&n) => cut_to(&format!("({})", plain), &n),
                ">>" if small && b.parse::<u32>().unwrap() < int_bits(&n) => plain,
                "<<" | ">>" if self.unchecked => format!("{}.wrapping_sh{}({}, :{})", atom(a), if op == "<<" { "l" } else { "r" }, b, n),
                "<<" => format!("{}{}.shl_{}({})", atom(a), site, n, b),
                ">>" => format!("{}{}.shr_{}({})", atom(a), site, n, b),
                "/" | "%" => format!("{}{} {} {}", atom(a), site, op, atom(b)),
                _ => plain,
            };
        }
        if op == "%" {
            return format!("{}.frem({})", atom(a), b);
        }
        plain
    }

    pub(super) fn operand(&mut self, e: &Expr) -> String {
        self.val(e)
    }

    pub(super) fn binary(&mut self, e: &Expr, op: &str, a: &Expr, b: &Expr) -> String {
        if let (Ty::RefMut(_), Ty::RefMut(_), false) = (self.own_ty(a), self.own_ty(b), self.cx.low) {
            self.wants_low = true;
        }
        if is_comparison(e) {
            self.compared(&self.own_ty(a));
            self.asks_where(a);
            self.asks_where(b);
        }
        if op == "&&" || op == "||" {
            let mut parts = Vec::new();
            let chained = self.chained;
            let mark = self.mark();
            for x in [a, b] {
                if x.id == b.id && op == "&&" {
                    self.learn(a, e);
                }
                self.chained = has_let(e);
                // What a pattern on the left took is not for a block on the right to say.
                let mut taken = std::mem::take(&mut self.takes);
                let s = self.cond(x);
                taken.append(&mut self.takes);
                self.takes = taken;
                self.chained = chained;
                let same = match &x.kind {
                    ExprKind::Binary(o, _, _) => o == op,
                    _ => false,
                };
                let bare = is_comparison(x) || same || (s.starts_with('!') && atom(&s[1..]) == s[1..]);
                parts.push(if bare { s } else { atom(&s) });
            }
            self.back_to(mark);
            // `((x in Some) && (y = x._0; true)) && y > 1`: what comes next can stand in there.
            if let (ExprKind::Let(_, _), Some(test), "&&") = (&a.kind, parts[0].strip_suffix("; true))"), op) {
                return format!("{}; {}))", test, parts[1]);
            }
            return parts.join(&format!(" {} ", op));
        }
        if let Some((x, n)) = self.one_bit(e) {
            let bit = format!("{}[{}]", atom(&self.rv(x)), strip_parens(&self.rv(n)));
            return if op == "&" { bit } else { format!("{} {} 0", bit, op) };
        }
        let equal = op == "==" || op == "!=";
        if let (true, Some(slot)) = (is_comparison(e), self.std_slot(&self.ty(a), if equal { "PartialEq" } else { "PartialOrd" }, &self.ty(b))) {
            let s = format!("{}.{}({})", atom(&self.rv(a)), slot, self.rv(b));
            return if !equal { format!("Rust.holds?({}, :{})", s, op) } else if op == "!=" { format!("!{}", s) } else { s };
        }
        if let (true, Some(s)) = (equal && self.cx.low, self.eq_in_place(a, b)) {
            return if op == "!=" { format!("!{}", s) } else { s };
        }
        if let Some(c) = self.cx.calls.get(&e.id).cloned() {
            let c = self.cx.close(&c);
            let mark = self.drop_mark();
            if !is_comparison(e) {
                self.lend_copies(&c, &[a, b], None);
            }
            let x = if is_comparison(e) { self.rv(a) } else { self.operand(a) };
            let y = if is_comparison(e) { self.rv(b) } else { self.operand(b) };
            let have = self.own_ty(a);
            let x = if is_comparison(e) { x } else { self.coerce(x, &have, &c.self_ty) };
            let mut both = if is_comparison(e) { vec![x, y] } else { self.guarded(&vec![a, b], vec![x, y], mark) };
            let y = both.remove(1);
            let x = both.remove(0);
            let r = self.cx.rnames[c.sig].clone();
            if is_word(&r) {
                let s = format!("{}.{}({})", atom(&x), self.name_ref(&c), y);
                return match self.cx.sigs[c.sig].name.as_str() {
                    "partial_cmp" => format!("Rust.holds?({}, :{})", s, op),
                    "eq" if op == "!=" => format!("!{}", s),
                    _ => s,
                };
            }
            if op == "!=" && self.cx.sigs[c.sig].name == "eq" {
                return format!("!{}.{}({})", atom(&x), self.name_ref(&c), y); // it has no `ne` of its own
            }
            // Generic operators may get a word for a name in the end, so always use a dot then.
            if c.args.is_empty() {
                self.instance(&c);
                return format!("{}{} {} {}", atom(&x), self.sites.plant(), r, atom(&y));
            }
            return format!("{}.{}({})", atom(&x), self.name_ref(&c), y);
        }
        let t = self.ty(a);
        let ordered = ["<", ">", "<=", ">="].contains(&op) && self.holds_order(&t);
        let differs = op == "!=" && self.holds_ne(&t);
        let x = self.rv(a);
        let y = if self.cx.is_pointer(&self.cx.types[a.id]) {
            self.coerced(b)
        } else if op == "+" {
            self.added(a, b)
        } else {
            self.rv(b)
        };
        if ["<", ">", "<=", ">="].contains(&op) && con_name(&t) == "fn" {
            self.wants_low = true; // by their addresses
            return format!("Rust::Ptr.code({}, Rust::T::Unit).addr {} Rust::Ptr.code({}, Rust::T::Unit).addr", x, op, y);
        }
        let (x, y) = match (con_name(&self.ty(a)).as_str(), con_name(&self.ty(b)).as_str()) {
            ("Cow", "Cow") => (x, y),
            ("Cow", _) if op == "+" => (x, y),
            ("Cow", _) => (format!("{}.v", atom(&x)), y),
            (_, "Cow") if is_comparison(e) => (x, format!("{}.v", atom(&y))),
            _ => (x, y),
        };
        if ordered {
            return format!("Rust.ordered?({}, :{}, {})", x, op, y);
        }
        if (op == "==" || op == "!=") && self.asks_for_same(&t) && con_name(&strip(&self.ty(b))) == "Rc" {
            return if differs { format!("{}.differs_from?({})", atom(&x), y) } else { format!("{}{}.same_or_equal?({})", if op == "!=" { "!" } else { "" }, atom(&x), y) };
        }
        if op == "==" || op == "!=" {
            if let Some(eq) = self.items_eq(&t, &self.ty(b)) {
                return format!("{}Rust.same_items?({}, {}, {})", if op == "!=" { "!" } else { "" }, x, y, eq);
            }
        }
        if (op == "==" || differs) && self.asks_eq(&t) {
            return format!("{}Rust.equal_items?({}, {})", if differs { "!" } else { "" }, x, y);
        }
        if differs {
            return format!("Rust.ne({}, {})", x, y);
        }
        if (op == "==" || op == "!=" && !self.own_ne.contains(&con_name(&strip(&t)))) && self.nested_float(&t) {
            // Ruby thinks an array holding NaN equals itself.
            return format!("{}Rust.eq({}, {})", if op == "!=" { "!" } else { "" }, x, y);
        }
        if is_comparison(e) {
            if self.nested_float(&t) {
                return format!("Rust.{}({}, {})", float_test(op), x, y);
            }
            if op != "==" && op != "!=" {
                // Ruby does not order these.
                match con_name(&strip(&t)).as_str() {
                    "bool" => return match op {
                        "<" => format!("!{} & {}", atom(&x), atom(&y)),
                        "<=" => format!("!{} | {}", atom(&x), atom(&y)),
                        ">" => format!("{} & !{}", atom(&x), atom(&y)),
                        _ => format!("{} | !{}", atom(&x), atom(&y)),
                    },
                    "()" => return format!("({}; {}; {})", x, y, op.ends_with('=')),
                    _ => {}
                }
            }
            return format!("{} {} {}", atom(&x), op, atom(&y));
        }
        let t = self.ty(a);
        if con_name(&t) == "Cow" {
            return format!("{} + {}", atom(&x), atom(&y));
        }
        let x = if op == "+" && con_name(&t) == "String" && self.leaves(a.id, self.cx.meant.get(&a.id).copied()) { vacate(&x, &t) } else { x };
        if self.asks_capacity && op == "+" && con_name(&t) == "String" {
            return format!("Rust.plus({}, {})", x, y);
        }
        if let Ty::Con(n, args) = strip(&t) {
            if (n == "HashSet" || n == "BTreeSet") && !scalar(&args[0]) {
                // What is in one of the two, or in both, is cloned.
                return self.dup_with(&format!("({} {} {})", atom(&x), op, atom(&y)), &strip(&t), "deep_dup");
            }
        }
        let safe = self.is_safe(op, a, b);
        self.arith_of(op, &x, &y, &t, safe)
    }

    // An Rc of something Eq is equal to itself, and nobody asks what is in it. That shows if the program compares
    // that itself, or if there is a way around to it again.
    pub(super) fn asks_for_same(&self, t: &Ty) -> bool {
        fn own(cx: &Cx, t: &Ty) -> bool {
            matches!(t, Ty::Con(n, args) if cx.is_user(n) || args.iter().any(|a| own(cx, &cx.full(a))))
        }
        match strip(t) {
            Ty::Con(n, args) if n == "Rc" && args.len() == 1 => {
                let inside = self.cx.full(&args[0]);
                own(&self.cx, &inside) && self.cx.implements(&inside, "Eq")
            }
            _ => false,
        }
    }

    // `text + &cow`: whatever comes after the plus in string addition turns into a &str.
    pub(super) fn added(&mut self, a: &Expr, b: &Expr) -> String {
        let y = self.rv(b);
        let have = self.own_ty(b);
        if con_name(&self.ty(a)) != "String" || ["str", "String"].contains(&con_name(&have).as_str()) {
            return y;
        }
        self.coerce(y, &have, &ref_to(con("str")))
    }

    // A condition gives up its temporaries before anything acts on it.
    pub(super) fn cond(&mut self, e: &Expr) -> String {
        if has_let(e) {
            return self.rv(e);
        }
        let mark = self.temps.len();
        let outer = self.quiet;
        self.listen(e);
        self.ends_here(e);
        let s = self.rv(e);
        self.quiet = outer;
        let done = self.drop_temps(mark);
        if done.is_empty() { s } else { format!("Rust.after({}) {{ {} }}", s, done.join("; ")) }
    }

    pub(super) fn cast(&mut self, inner: &Expr, to: &Ty) -> String {
        if let (Ty::Fn(_, _), false) = (self.own_ty(inner), matches!(peel(to), Ty::Fn(_, _))) {
            self.compared(&self.own_ty(inner));
        }
        if let (Ty::Con(_, x), true) = (to, is_mark(to, "*ptr")) {
            return self.pointer_to(inner, &x[0]);
        }
        if let (Ty::Con(_, x), true, Ty::Con(n, from)) = (to, self.cx.low && is_mark(to, "NonNull"), self.exact_ty(inner)) {
            if n == "NonNull" {
                let s = self.expr(inner);
                return self.retype(s, &from[0], &x[0]);
            }
        }
        // `x as &mut dyn Trait` does what writing that type on a variable does.
        if con_name(&strip(to)).starts_with("dyn ") || is_con(&strip(to), "Iter") || matches!(to, Ty::Con(n, a) if n == "Rc" && con_name(&a[0]).starts_with("dyn ")) {
            return self.val(inner);
        }
        match to {
            Ty::RefMut(t) => {
                // To a raw pointer. `&x as *const T` still has to point at x itself.
                if let Ty::Ref(x) | Ty::RefMut(x) = self.own_ty(inner) {
                    if let Some(field) = self.wraps(&x, t) {
                        let class = self.class_ref(t);
                        let s = if let ExprKind::Ref(_, x) = &inner.kind { self.mutref(x) } else { self.expr(inner) };
                        let named = position(&field).is_none();
                        return if named { format!("{}[{}: {}]", class, field, s) } else { format!("{}[{}]", class, s) };
                    }
                    if let Some(field) = self.wraps(t, &x) {
                        let s = self.expr(inner);
                        return self.read_field(&s, &field, &x);
                    }
                }
                if let ExprKind::Ref(_, x) = &inner.kind {
                    let s = self.mutref(x);
                    return self.as_expected(s, inner); // `&mut guard as &mut T`
                }
                if let (Ty::Ref(x) | Ty::RefMut(x), false) = (self.own_ty(inner), self.cx.low) {
                    // A pointer to a mere number has little use but its address, and one to a list that becomes
                    // one to an item is for finding the others.
                    let list = |t: &Ty| con_name(t) == "Vec" || con_name(t) == "Array";
                    self.wants_low = self.wants_low || self.kind(&x) == Kind::Value || list(&x) && !list(t);
                }
                if let Ty::Con(n, _) = self.ty(inner) {
                    if is_int(&n) {
                        self.wants_low = self.wants_low || !matches!(&inner.kind, ExprKind::Int(s, _) if s == "0");
                        return "nil".to_string();
                    }
                }
                return self.expr(inner);
            }
            Ty::Con(n, _) if is_int(n) && matches!(self.own_ty(inner), Ty::RefMut(_)) => self.wants_low = true,
            Ty::Ref(_) | Ty::Fn(_, _) => return self.val(inner),
            // `x as Rc<..>`, or the type it has anyway.
            Ty::Con(n, _) if !is_int(n) && !is_float(n) && n != "char" && n != "bool" => return self.val(inner),
            _ => {}
        }
        let s = self.rv(inner);
        let from = con_name(&self.ty(inner));
        let to = con_name(to);
        if from == to {
            return s;
        }
        if is_float(&to) {
            let word = if to == "f64" { "to_f" } else { "f32" };
            return format!("{}.{}", atom(&s), word);
        }
        if to == "char" {
            return format!("Rust.char({})", s);
        }
        if !is_int(&to) {
            return s;
        }
        if is_int(&from) {
            let literal = is_digits(&s) && s.len() < 3;
            return if literal || int_fits(&from, &to) || self.span(inner).zip(type_span(&to)).is_some_and(|(s, t)| covers(t, s)) { s } else { cut_to(&atom(&s), &to) };
        }
        let cut = if int_bits(&to) < 64 { format!(".as_{}", to) } else { String::new() };
        match from.as_str() {
            "f64" => format!("Rust.float_to_int({}, :{})", s, to),
            "f32" => format!("Rust.float_to_int({}.to_f, :{})", atom(&s), to),
            "bool" => format!("({} ? 1 : 0)", atom(&s)),
            "char" => if int_bits(&to) < 32 { cut_to(&format!("{}.ord", atom(&s)), &to) } else { format!("{}.ord", atom(&s)) },
            "*ptr" => {
                self.asks_where(inner);
                self.found.want("where".to_string());
                format!("{}.addr{}", atom(&s), cut)
            }
            "fn" if self.cx.low => format!("Rust::Ptr.code({}, Rust::T::Unit).addr{}", s, cut),
            "fn" => format!("{}.object_id{}", atom(&s), cut),
            _ => {
                let fits = self.cx.discriminants(&from).iter().all(|d| crate::consteval::wrap(*d, &to) == *d);
                if fits { format!("{}.discr", atom(&s)) } else { format!("{}.discr.as_{}", atom(&s), to) }
            }
        }
    }

    // Two enums whose `eq` wants to know where they are.
    pub(super) fn eq_in_place(&mut self, a: &Expr, b: &Expr) -> Option<String> {
        let t = self.ty(a);
        if !self.cx.is_user(&con_name(&t)) || self.kind(&t) != Kind::Value {
            return None;
        }
        let with = strip(&self.ty(b));
        let c = self.cx.callee(&strip(&t), "eq", &vec![with])?;
        if !self.may_take_place(&c) {
            return None;
        }
        let (x, y) = (self.where_it_is(a)?, self.where_it_is(b)?);
        let (it, me) = (free_name("x", &y), free_name("me", &y));
        Some(format!("Rust.on({}) {{ |{}, {}| {}{}.{}({}, {}) }}", x, it, me, self.sites.plant(), it, self.name_ref(&c), y, me))
    }

    fn where_it_is(&mut self, e: &Expr) -> Option<String> {
        let t = self.exact_ty(e);
        if is_held(&peel(&t)) {
            // A Box that is an object of its own is the place of what is in it.
            let mut s = self.hold(e);
            let mut at = self.own_ty(e);
            while let Ty::Ref(x) | Ty::RefMut(x) = &at {
                let next = *x.clone();
                s = self.step(s, &at);
                at = next;
            }
            return Some(s).filter(|_| is_held(&at) && !is_held(&payload(&at)[0]));
        }
        match t {
            Ty::Ref(x) | Ty::RefMut(x) if con_name(&x) == "Box" || matches!(*x, Ty::Ref(_) | Ty::RefMut(_)) => None,
            Ty::Ref(_) | Ty::RefMut(_) => Some(self.expr(e)),
            Ty::Con(_, _) if self.is_place(e) => Some(format!("{}.cell", self.place(e, false))),
            _ => None,
        }
    }

    // `v.as_ptr() as usize`: if v is empty, the answer depends on whether it has room.
    pub(super) fn asks_where(&mut self, e: &Expr) {
        if !self.cx.low {
            return;
        }
        let t = self.exact_ty(e);
        if is_con(&t, "*ptr") {
            self.found.want(format!("where {}", show(&payload(&t)[0]))); // see `part_with_place`
        }
        let ExprKind::Method(x, m, _, _) = &e.kind else { return };
        if self.empties && !self.asks_capacity && ["as_ptr", "as_mut_ptr"].contains(&m.as_str()) {
            let t = self.ty(x);
            if is_con(&t, "String") || is_con(&t, "Vec") && !is_slice(&t) {
                self.found.want("rings".to_string());
            }
        }
    }

    // `Vec::from(slice)`, or anything else that owns its items, starts with copies of what was borrowed.
    pub(super) fn owned_list(&mut self, s: &str, from: &Ty, to: &Ty) -> Option<String> {
        let list = strip(&peel(from));
        let borrows = matches!(peel(to), Ty::Ref(_) | Ty::RefMut(_)) || con_name(to) == "Cow";
        if con_name(&list) == "str" && matches!(peel(from), Ty::Ref(_) | Ty::RefMut(_)) && !borrows && ["Rc", "str", "dyn Error"].contains(&con_name(to).as_str()) {
            // The String it is a piece of may change, and so may the copy, which a literal of Ruby's does not.
            return Some(if s.starts_with('"') { format!("+{}", s) } else { format!("{}.dup", atom(s)) });
        }
        // An `Rc<str>` made of a Cow has the text in it, and a `Box<str>` is that.
        const LENT: [&str; 4] = ["str", "std::CStr", "std::OsStr", "std::Path"];
        let end = if is_con(to, "Rc") { strip(&payload(to)[0]) } else { strip(to) };
        if is_con(&peel(from), "Cow") && (LENT.contains(&con_name(&end).as_str()) || is_slice(&end)) {
            // (A Cow of a CStr may own a CString, which is a type of its own to Ruby.)
            let boxed = self.cx.callee(&con("std::CString"), "into_boxed_c_str", &Vec::new()).filter(|_| is_con(&end, "std::CStr"));
            let boxed = boxed.map(|c| format!(" {{ |x| x.{} }}", self.name_ref(&c)));
            return Some(format!("Rust.owned({}){}", s, boxed.unwrap_or_default()));
        }
        if !matches!(peel(from), Ty::Ref(_) | Ty::RefMut(_)) || borrows || !["Vec", "Array"].contains(&con_name(&list).as_str()) {
            return None;
        }
        let item = payload(&list)[0].clone();
        let shared = self.is_flat(&item) || self.dup_parts(&item).as_deref() == Some("false");
        Some(if shared { format!("{}.dup", atom(s)) } else {
            let place = if is_con(to, "Rc") { "core/src/ops/function.rs:250:5" } else if is_slice(to) { "core/src/clone/uninit.rs:45:43" } else { "alloc/src/slice.rs:432:38" };
            let copy = self.dup_with(s, &list, "deep_dup");
            self.clone_site(copy, &item, place)
        })
    }

    pub(super) fn convert(&mut self, s: &str, from: &Ty, to: &Ty, line: usize) -> String {
        if show(from) == show(to) {
            return s.to_string();
        }
        // `impl Into<Signed> for Own`, whatever else there is an `impl From` for.
        if self.cx.is_user(&con_name(from)) && !self.cx.impls_for(from, "Into", &vec![to.clone()]).is_empty() {
            if let Some(c) = self.cx.callee_in(from, &con1("Into", to.clone()), "into") {
                return format!("{}.{}", atom(s), self.name_ref(&c));
            }
        }
        if is_own(from) || is_own(to) {
            // Somebody's own `From<X> for Box<Y>`, or from a Box.
            if let Some(c) = self.cx.callee(to, "from", &vec![from.clone()]) {
                // (Std's `From<T> for Box<T>` has nothing to do.)
                if self.cx.sigs[c.sig].name == "from" && self.cx.matches(&self.cx.sigs[c.sig].params[0], from, &mut HashMap::new()) {
                    let class = self.class_ref(&peel(to));
                    return format!("{}.{}({})", class, self.name_ref(&c), s);
                }
            }
        }
        let (from, to) = (&peel(from), &peel(to));
        // (But `From<T> for Rc<T>` puts it in there as it is.)
        if leads_to_held(from) && payload(to).first().is_none_or(|t| peel(t) != *from) {
            let s = self.step(s.to_string(), from);
            let inside = unmark(from).unwrap_or(strip_ref(from));
            return self.convert(&s, &self.cx.full(&inside), to, line);
        }
        if let (true, Some(inside)) = (is_held(to), unmark(to)) {
            let made = self.convert(s, from, &self.cx.full(&inside), line);
            return self.boxed_up(made, to);
        }
        let name = con_name(to);
        if self.cx.in_rust(&name) || name == "Waker" {
            // `impl From<String> for PathBuf` in src/std has a template instead of a body.
            let written = self.cx.lookup_all(to, "from").into_iter().find(|i| {
                let sig = &self.cx.sigs[*i];
                !sig.user && !sig.rb.is_empty() && sig.owner == name && sig.params.len() == 1 && sig.params[0] == *from
            });
            if let Some(id) = written {
                let rb = self.cx.sigs[id].rb.clone();
                return if rb == "$1" { s.to_string() } else { rb.replace("$1", &if rb.contains("$1.") { atom(s) } else { s.to_string() }) };
            }
            // Where a function is passed on, a `&OsStr` may come as the OsStr it is to Ruby.
            let fits = |cx: &crate::infer::Cx, c: &Callee, from: &Ty| cx.sigs[c.sig].params.first().is_some_and(|p| cx.matches(p, from, &mut HashMap::new()));
            let mut found = self.cx.callee(to, "from", &vec![from.clone()]);
            if found.as_ref().is_some_and(|c| !fits(&self.cx, c, from)) {
                let lent = ref_to(from.clone());
                found = self.cx.callee(to, "from", &vec![lent.clone()]).filter(|c| fits(&self.cx, c, &lent)).or(found);
            }
            if let Some(c) = found {
                let class = self.class_ref(to);
                return format!("{}.{}({})", class, self.name_ref(&c), s);
            }
        }
        // `impl From<Mine> for u32`.
        if self.cx.in_rust(&con_name(from)) {
            if let Some(c) = self.cx.callee(to, "from", &vec![from.clone()]) {
                if self.cx.matches(&self.cx.sigs[c.sig].params[0], from, &mut HashMap::new()) {
                    let class = self.class_ref(to);
                    return format!("{}.{}({})", class, self.name_ref(&c), s);
                }
            }
        }
        if let Some(c) = self.cx.callee(&strip(from), "into", &Vec::new()) {
            return format!("{}.{}", atom(s), self.name_ref(&c));
        }
        let mut s = s.to_string();
        if let Ty::RefMut(_) = from {
            s = self.step(s, from);
        }
        let have = con_name(from);
        if let Some(all) = self.gather(&s, to) {
            return all;
        }
        if let Some(copy) = self.owned_list(&s, from, to) {
            s = copy;
        }
        // `From<T> for Rc<T>`, also if that T is an Arc.
        let deep = |t: &Ty| {
            let (mut n, mut t) = (0, t.clone());
            while con_name(&t) == name {
                n += 1;
                let Some(inside) = payload(&t).first().cloned() else { break };
                t = peel(&inside);
            }
            n
        };
        let around = deep(to) > deep(from);
        match name.as_str() {
            "String" => format!("Rust.string({})", s),
            "f64" => format!("{}.to_f", atom(&s)),
            "f32" => format!("{}.f32", atom(&s)),
            "char" if have == "u8" => format!("Rust.char({})", s),
            "Option" if around => format!("Some[{}]", s),
            "Poll" if around => format!("Rust::Poll::Ready[{}]", s),
            "Cow" if have != "Cow" => format!("Rust::Cow::{}[{}]", if show(from).starts_with('&') { "Borrowed" } else { "Owned" }, s),
            "Cell" | "RefCell" | "UnsafeCell" | "Mutex" | "RwLock" if around => format!("Rust::{}.new({})", name, s),
            "OnceCell" | "OnceLock" if around => format!("Rust::{}.new(Some[{}])", name, s),
            "Rc" if have == "std::CString" || have == "std::CStr" => {
                let mut own = s;
                for (t, way) in [("std::CStr", "to_owned"), ("std::CString", "into_boxed_c_str")] {
                    if t == have || t == "std::CString" {
                        let c = self.cx.callee(&con(t), way, &Vec::new()).unwrap();
                        own = format!("{}.{}", atom(&own), self.name_ref(&c));
                    }
                }
                format!("Rust::Rc.new({})", own)
            }
            "Rc" if around => format!("Rust::Rc.new({})", s),
            "Vec" if have == "str" || have == "String" => format!("{}.bytes", atom(&s)),
            "Array" if have == "tuple" => format!("{}.to_a", atom(&s)),
            "tuple" if have == "Array" => format!("Tuple.new({})", s),
            "Vec" if have == "Cow" && is_slice(&strip(to)) => s, // see `owned_list`
            "Vec" if have == "Cow" => format!("{}.into_owned", atom(&s)),
            "str" | "std::CStr" | "std::OsStr" | "std::Path" if have == "Cow" => s,
            "Vec" if have != "Vec" && have != "Array" => format!("{}.to_a", atom(&s)),
            "AtomicPtr" => format!("Rust::Atomic.new({}, :ptr)", s),
            _ if name.starts_with("Atomic") && have != name => format!("Rust::Atomic.new({}, :{})", s, name[6..].to_lowercase()),
            "HashMap" => format!("{}.to_h", atom(&s)),
            "HashSet" => format!("{}.to_set", atom(&s)),
            "BTreeMap" => format!("Rust::BTreeMap.from({})", s),
            "BTreeSet" | "BinaryHeap" if have != name => format!("Rust::{}.new({})", name, s),
            _ => {
                if name.starts_with("dyn ") {
                    return self.coerce(s, from, to);
                }
                if is_int(&name) {
                    return if scalar(from) && is_int(&con_name(from)) { s } else { format!("Rust.to_int({})", s) };
                }
                // `x.try_into()?` that cannot fail: there will never be an error to convert.
                if name == con_name(from) || con_name(from) == "Infallible" || (name == "Vec" || name == "VecDeque" || name == "LinkedList") {
                    return s;
                }
                // `path_buf.into()` as a `Box<Path>`, `text.into()` as a `Box<str>`: both are the same class.
                if [("String", "str"), ("std::PathBuf", "std::Path"), ("std::OsString", "std::OsStr")].contains(&(have.as_str(), name.as_str())) {
                    return s;
                }
                die(line, &format!("no conversion from `{}` to `{}`", show(from), show(to)))
            }
        }
    }

    // TryFrom, into the Ok type of `out`.
    pub(super) fn try_convert(&mut self, s: &str, from: &Ty, out: &Ty, line: usize) -> String {
        let to = payload(out)[0].clone();
        let name = con_name(&to);
        if show(&self.cx.full(from)) == show(&self.cx.full(&to)) {
            return format!("Ok[{}]", s); // everything becomes itself, and nobody can write an impl for that
        }
        if (self.cx.is_user(&name) || self.cx.in_rust(&con_name(from))) && !self.cx.turns_into(from, &to) {
            if let Some(c) = self.cx.callee(&to, "try_from", &vec![from.clone()]) {
                let class = self.class_ref(&to);
                return format!("{}.{}({})", class, self.name_ref(&c), s);
            }
        }
        if name == "Array" {
            let owned = con_name(&payload(out)[1]) != "TryFromSliceError";
            let copy = self.owned_list(s, from, &to);
            let s = copy.as_deref().unwrap_or(s);
            if matches!(to, Ty::RefMut(_)) || self.cx.low && matches!(to, Ty::Ref(_)) {
                // `&[T; N]` is the same memory as the slice it is made from.
                return format!("Rust.to_array_view({}, {})", s, &con_name(&payload(&strip(&to))[1])[1..]);
            }
            return format!("Rust.to_array({}, {}{})", s, &con_name(&payload(&strip(&to))[1])[1..], if owned { ", slice: false" } else { "" });
        }
        if name == "String" && con_name(from) == "Vec" {
            return format!("Rust.from_utf8({}, owned: true)", s);
        }
        if (is_int(&name) || name == "char") && !self.cx.is_user(&con_name(from)) {
            return format!("Rust.try_int({}, :{})", s, name);
        }
        let from = &self.cx.full(from);
        if name == "Rc" && con_name(from) == "Rc" && show(&to) != show(from) {
            // `Rc<[T]>` as an `Rc<[T; N]>`: the same one, if it is that long.
            if let (Ty::Con(n, a), true) = (&payload(&to)[0], is_slice(&payload(from)[0])) {
                if n == "Array" {
                    return format!("{}.then {{ |x| x.v.size == {} ? Ok[x] : Err[x] }}", atom(s), &con_name(&a[1])[1..]);
                }
            }
        }
        if con_name(&payload(out)[1]) != "Infallible" {
            die(line, &format!("no conversion from `{}` to `{}`", show(from), show(&to)));
        }
        format!("Ok[{}]", self.convert(s, from, &to, line))
    }

    pub(super) fn try_expr(&mut self, inner: &Expr) -> String {
        let own = self.own_ty(inner);
        let s = if self.is_place(inner) && self.needs_drop(&own) { self.move_out(inner) } else { self.expr(inner) };
        self.saw_return = true;
        let t = self.ty(inner);
        if con_name(&t) == "Option" {
            let none = self.way_out(inner.id, "None");
            if let Some(item) = self.or_nil(inner, &s) {
                return format!("{} || (return {})", item, none);
            }
            return format!("{}.try {{ return {} }}", atom(&s), none);
        }
        if con_name(&t) == "ControlFlow" {
            return format!("{}.try {{ |b| return {} }}", atom(&s), self.way_out(inner.id, "Rust::ControlFlow::Break[b]"));
        }
        let ret = self.cx.full(&self.rets[self.rets.len() - 1]);
        if con_name(&t) == "Poll" || con_name(&ret) == "Poll" {
            // An Err leaves as whatever this function wraps its errors in.
            let from = result_in(&t).map(|r| r[1].clone()).unwrap_or(unit());
            let to = result_in(&ret).map(|r| r[1].clone()).unwrap_or(unit());
            let conv = self.convert("e", &from, &to, inner.line);
            return format!("{}.try {{ |e| return {} }}", atom(&s), self.way_out(inner.id, &wrap_err(&ret, &format!("Err[{}]", conv))));
        }
        let mut conv = "e".to_string();
        if let (Ty::Con(_, a), Ty::Con(n, b)) = (&t, &ret) {
            if n == "Result" {
                conv = self.convert("e", &a[1], &b[1], inner.line);
            }
        }
        format!("{}.try {{ |e| return {} }}", atom(&s), self.way_out(inner.id, &format!("Err[{}]", conv)))
    }
}
