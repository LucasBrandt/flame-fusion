// What the whole program does and never does, found out before the first function is written: what may panic, what is
// loud, which capacities somebody looks at.
use super::*;

// Does this `eq` say yes, for sure, when it gets the same value twice? Ruby does not ask then.
// Methods of the program's own that are called without being named.
const UNSAID: [&str; 41] = [
    "fmt", "eq", "ne", "cmp", "partial_cmp", "lt", "le", "gt", "ge", "neg", "not", "deref", "deref_mut", "index", "index_mut", "next", "into_iter", "add", "sub", "mul", "div", "rem", "bitand", "bitor",
    "bitxor", "shl", "shr", "add_assign", "sub_assign", "mul_assign", "div_assign", "rem_assign", "bitand_assign", "bitor_assign", "bitxor_assign", "shl_assign", "shr_assign", "drop", "hash", "clone",
    "default",
];

// An iterator that evidently calls nobody.
fn is_plain_chain(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Method(x, m, _, args) => ["iter", "iter_mut", "chars", "bytes", "keys", "values", "chunks", "windows"].contains(&m.as_str()) || args.is_empty() && ["rev", "into_iter", "enumerate", "copied"].contains(&m.as_str()) && (is_plain_chain(x) || m == "into_iter"),
        ExprKind::Range(_, _, _) => true,
        _ => false,
    }
}

pub(super) fn equals_itself(f: &FnDef) -> bool {
    let other = match f.params.first().map(|p| &p.pat.kind) {
        Some(PatKind::Bind(name, _, _, None)) => name.as_str(),
        _ => return false,
    };
    f.body.as_ref().is_some_and(|b| b.stmts.is_empty() && b.tail.as_ref().is_some_and(|e| holds_for_same(e, other)))
}

pub(super) fn holds_for_same(e: &Expr, other: &str) -> bool {
    let twins = |a: &Expr, b: &Expr| mirrors(a, b, other) || mirrors(b, a, other);
    match &e.kind {
        ExprKind::Bool(yes) => *yes,
        ExprKind::Block(b) => b.stmts.is_empty() && b.tail.as_ref().is_some_and(|e| holds_for_same(e, other)),
        ExprKind::Binary(op, a, b) if op == "&&" => holds_for_same(a, other) && holds_for_same(b, other),
        ExprKind::Binary(op, a, b) if op == "==" => match (&a.kind, &b.kind) {
            (ExprKind::Method(x, m, _, args), ExprKind::Path(p)) if m == "cmp" && args.len() == 1 && p.segs[p.segs.len() - 1] == "Equal" => twins(x, &args[0]),
            _ => twins(a, b),
        },
        ExprKind::Method(a, m, _, args) if m == "eq" && args.len() == 1 => twins(a, &args[0]),
        ExprKind::Call(f, args) if args.len() == 2 => matches!(&f.kind, ExprKind::Path(p) if ["eq", "ptr_eq"].contains(&p.segs[p.segs.len() - 1].as_str())) && twins(&args[0], &args[1]),
        _ => false,
    }
}

// The same for a `cmp` or a `partial_cmp`: does it say `Equal` of two that are one, whatever is in there?
fn ranks_with_itself(f: &FnDef) -> bool {
    fn ties(e: &Expr, other: &str) -> bool {
        match &e.kind {
            ExprKind::Block(b) => b.stmts.is_empty() && b.tail.as_ref().is_some_and(|e| ties(e, other)),
            ExprKind::Closure(_, body, _) => ties(body, other),
            ExprKind::Method(a, m, _, args) => match (m.as_str(), args.len()) {
                ("cmp" | "total_cmp", 1) => mirrors(a, &args[0], other) || mirrors(&args[0], a, other),
                ("then" | "then_with", 1) => ties(a, other) && ties(&args[0], other),
                ("reverse", 0) => ties(a, other),
                _ => false,
            },
            ExprKind::Call(f, args) if args.len() == 1 => matches!(&f.kind, ExprKind::Path(p) if p.segs[p.segs.len() - 1] == "Some") && ties(&args[0], other),
            _ => false,
        }
    }
    let other = match f.params.first().map(|p| &p.pat.kind) {
        Some(PatKind::Bind(name, _, _, None)) => name.as_str(),
        _ => return false,
    };
    f.body.as_ref().is_some_and(|b| b.stmts.is_empty() && b.tail.as_ref().is_some_and(|e| ties(e, other)))
}

// Is `b` what `a` is, with `other` for `self`?
pub(super) fn mirrors(a: &Expr, b: &Expr, other: &str) -> bool {
    match (&a.kind, &b.kind) {
        (ExprKind::Path(p), ExprKind::Path(q)) => p.is_self() && q.segs.len() == 1 && q.segs[0] == other,
        (ExprKind::Field(x, n), ExprKind::Field(y, m)) => n == m && mirrors(x, y, other),
        (ExprKind::Method(x, n, _, xs), ExprKind::Method(y, m, _, ys)) => n == m && xs.is_empty() && ys.is_empty() && mirrors(x, y, other),
        (ExprKind::Ref(_, x), ExprKind::Ref(_, y)) => mirrors(x, y, other),
        (ExprKind::Unary(o, x), ExprKind::Unary(p, y)) => o == p && mirrors(x, y, other),
        (ExprKind::Ref(_, x), _) => mirrors(x, b, other),
        (_, ExprKind::Ref(_, y)) => mirrors(a, y, other),
        _ => false,
    }
}

// Is there a type with more of its own kind inside, as in a tree?
pub(super) fn holds_itself(p: &Program) -> bool {
    fn words(t: &Ty, out: &mut HashSet<String>) {
        match t {
            Ty::Con(n, args) => {
                out.insert(n.clone());
                args.iter().for_each(|a| words(a, out));
            }
            Ty::Tag(_, x) => words(x, out),
            _ => {} // nothing derived goes through a reference more often than the program made one
        }
    }
    let mut holds: HashMap<String, HashSet<String>> = HashMap::new();
    for s in &p.structs {
        s.fields.iter().for_each(|f| words(&f.ty, holds.entry(s.name.clone()).or_default()));
    }
    for e in &p.enums {
        e.variants.iter().for_each(|v| v.fields.iter().for_each(|f| words(&f.ty, holds.entry(e.name.clone()).or_default())));
    }
    holds.keys().any(|start| {
        let mut todo = vec![start];
        let mut seen: HashSet<&String> = HashSet::new();
        while let Some(n) = todo.pop() {
            for m in holds.get(n).into_iter().flatten() {
                if m == start {
                    return true;
                }
                if holds.contains_key(m) && seen.insert(m) {
                    todo.push(m);
                }
            }
        }
        false
    })
}

// A `size_hint` nobody notices being called: it only reads what is there. Anything else is called
// exactly when std would, which is when a collection makes room.
pub(super) fn just_looks(b: &Block) -> bool {
    let mut plain = true;
    walk_block(b, &mut |e| match &e.kind {
        ExprKind::Path(p) => plain = plain && p.segs[p.segs.len() - 1] != "MAX",
        ExprKind::Field(_, _) | ExprKind::Tuple(_) | ExprKind::Int(_, _) | ExprKind::Block(_) => {}
        ExprKind::Call(f, _) => plain = plain && matches!(&f.kind, ExprKind::Path(p) if p.segs[p.segs.len() - 1] == "Some"),
        ExprKind::Method(x, m, _, _) => plain = plain && ["len", "size_hint"].contains(&m.as_str()) && !matches!(&x.kind, ExprKind::Path(p) if p.is_self()),
        _ => plain = false,
    });
    plain
}

// A method that only calls the one of the same name on what is inside: `match self { Left(x) => x.collect(), Right(x) => x.collect() }`.
// Of an iterator, nobody can tell that from what std does without it, unless the one inside does it its own way.
fn hands_on(name: &str, e: &Expr) -> bool {
    let part = |e: &Expr| matches!(&e.kind, ExprKind::Path(_) | ExprKind::Field(_, _));
    match &e.kind {
        ExprKind::Block(b) => b.stmts.is_empty() && b.tail.as_ref().is_some_and(|t| hands_on(name, t)),
        ExprKind::Match(_, arms) => arms.iter().all(|a| a.guard.is_none() && hands_on(name, &a.body)),
        ExprKind::Method(x, m, _, args) => {
            let inside = match &x.kind {
                ExprKind::Method(x, map, _, with) => map == "map" && part(x) && with.iter().all(part), // `x.map(Left).collect()`
                _ => part(x) && !matches!(&x.kind, ExprKind::Path(p) if p.is_self()),
            };
            m == name && inside && args.iter().all(part)
        }
        _ => false,
    }
}

// Library functions that neither panic nor call anything the program wrote. One that is missing here
// only costs a variable: see Gen::guarded.
pub(super) const CALM: [&str; 44] = [
    "new", "Some", "Ok", "Err", "from", "to_string", "to_owned", "clone", "len", "is_empty", "as_str", "as_ref", "as_mut", "iter", "iter_mut", "into_iter",
    "chars", "bytes", "trim", "into", "is_some", "is_none", "is_ok", "is_err", "unwrap_or", "ok", "err", "to_vec", "as_bytes", "as_slice", "push", "push_str",
    "push_back", "push_front", "pop", "get", "first", "last", "take", "min", "max", "keys", "values", "starts_with",
];

// The same for one of std's functions, which may call one of the program's.
fn std_quits(name: &str, risky: &HashSet<String>) -> bool {
    let copies = ["from", "into"].contains(&name) && risky.contains("clone"); // (a list from a slice)
    copies || !CALM.contains(&name) || super::blocks::LOOKERS.iter().any(|(std, own, _)| *std == name && risky.contains(*own))
}

// Might evaluating this end in a panic, or leave the expression around it? `risky` are the program's
// own functions that may.
pub(super) fn may_quit(e: &Expr, risky: &HashSet<String>) -> bool {
    let mut quits = false;
    walk(e, &mut |x| quits = quits || quits_here(x, risky));
    quits
}

pub(super) fn quits_here(x: &Expr, risky: &HashSet<String>) -> bool {
    match &x.kind {
        ExprKind::Int(_, _) | ExprKind::Float(_) | ExprKind::Str(_) | ExprKind::Char(_) | ExprKind::Bool(_) | ExprKind::Path(_) => false,
        ExprKind::Field(_, _) => risky.contains("deref") || risky.contains("deref_mut"),
        ExprKind::Ref(_, _) | ExprKind::Cast(_, _) | ExprKind::Tuple(_) | ExprKind::Array(_, _) | ExprKind::Struct(_, _, _) => false,
        ExprKind::Closure(_, _, _) | ExprKind::Let(_, _) | ExprKind::Range(_, _, _) => false,
        // Things get dropped where these end.
        ExprKind::Block(_) | ExprKind::If(_, _, _) | ExprKind::Match(_, _) => risky.contains("drop"),
        ExprKind::Unary(op, a) => match op.as_str() {
            "-" => !matches!(&a.kind, ExprKind::Int(_, _) | ExprKind::Float(_)),
            "*" => risky.contains("deref") || risky.contains("deref_mut"),
            _ => risky.contains("not"),
        },
        ExprKind::Binary(op, _, _) => match op.as_str() {
            "+" | "-" | "*" | "/" | "%" | "<<" | ">>" => true,
            "==" | "!=" => risky.contains("eq") || risky.contains("ne"),
            "<" | "<=" | ">" | ">=" => ["partial_cmp", "cmp", "lt", "le", "gt", "ge"].iter().any(|m| risky.contains(*m)),
            "&" | "|" | "^" => ["bitand", "bitor", "bitxor"].iter().any(|m| risky.contains(*m)),
            _ => false,
        },
        ExprKind::Assign(op, _, _) => op != "=",
        ExprKind::Call(f, _) => match &f.kind {
            ExprKind::Path(p) => {
                let name = &p.canon[p.canon.len() - 1];
                if risky.contains(&format!("calm {}", name)) { risky.contains("drop") || risky.contains(name) } else { std_quits(name, risky) && !name.starts_with(|c: char| c.is_uppercase()) }
            }
            _ => true,
        },
        ExprKind::Method(_, name, _, _) => if risky.contains(&format!("calm {}", name)) { risky.contains("drop") || risky.contains(name) } else { std_quits(name, risky) },
        ExprKind::Format(pieces) => risky.contains("fmt") && pieces.iter().any(|p| p.arg.is_some()),
        ExprKind::Macro(name, _) => !["vec", "println", "print", "eprintln", "eprint", "format", "matches"].contains(&name.as_str()),
        _ => true,
    }
}

// Which of the program's functions may panic. The others are in there too, as calm ones.
pub(super) fn find_risky(bodies: &[(&str, Vec<&Expr>)]) -> HashSet<String> {
    let mut out: HashSet<String> = bodies.iter().map(|(name, _)| format!("calm {}", name)).collect();
    loop {
        let before = out.len();
        for (name, body) in bodies {
            if !out.contains(*name) && body.iter().any(|x| quits_here(x, &out)) {
                out.insert(name.to_string());
            }
        }
        if out.len() == before {
            return out;
        }
    }
}

// Can it panic where nobody says `panic!`? By overflow, an index, an unwrap, a RefCell that is taken.
pub(super) fn stumbles(body: &[&Expr]) -> bool {
    const METHODS: [&str; 26] = [
        "unwrap", "expect", "unwrap_err", "expect_err", "borrow", "borrow_mut", "lock", "pow", "abs", "sum", "product", "split_at", "split_at_mut", "remove", "swap", "swap_remove", "insert",
        "drain", "chunks", "chunks_exact", "windows", "step_by", "clamp", "copy_from_slice", "rem_euclid", "div_euclid",
    ];
    fn is_float(e: &Expr) -> bool {
        match &e.kind {
            ExprKind::Float(_) => true,
            ExprKind::Cast(_, t) => ["f32", "f64"].contains(&con_name(t).as_str()),
            ExprKind::Unary(_, x) => is_float(x),
            ExprKind::Binary(_, a, b) => is_float(a) || is_float(b),
            _ => false,
        }
    }
    body.iter().any(|e| {
        match &e.kind {
            ExprKind::Index(_, _) => true,
            ExprKind::Binary(op, _, _) => ["+", "-", "*", "/", "%", "<<", ">>"].contains(&op.as_str()) && !is_float(e),
            ExprKind::Assign(op, _, x) => op != "=" && !is_float(x),
            ExprKind::Unary(op, x) => op == "-" && !matches!(&x.kind, ExprKind::Int(_, _)) && !is_float(x),
            ExprKind::Method(_, m, _, _) => METHODS.contains(&m.as_str()),
            ExprKind::Macro(m, _) => m.starts_with("assert"),
            _ => false,
        }
    })
}

// Does it panic, or print something, whatever it is there for?
pub(super) fn sounds(body: &[&Expr]) -> bool {
    const MACROS: [&str; 9] = ["print", "println", "eprint", "eprintln", "dbg", "panic", "unreachable", "todo", "unimplemented"];
    stumbles(body) || body.iter().any(|e| {
        match &e.kind {
            ExprKind::Macro(m, _) => MACROS.contains(&m.as_str()),
            ExprKind::Path(path) => ["stdout", "stderr"].contains(&path.canon[path.canon.len() - 1].as_str()),
            _ => false,
        }
    })
}

// The types that have a `fmt` of their own which does that (`stumbles`, say), itself or in a function that it calls.
pub(super) fn whose_fmt(p: &Program, calls: &HashMap<String, HashSet<String>>, bodies: &[(&str, Vec<&Expr>)], does: &dyn Fn(&[&Expr]) -> bool) -> HashSet<String> {
    let mut out = HashSet::new();
    let fmts: Vec<(&Ty, Vec<&Expr>)> = p.impls.iter().filter(|im| !is_lib_line(im.line)).flat_map(|im| im.fns.iter().filter(|f| f.name == "fmt").filter_map(|f| f.body.as_ref()).map(|b| (&im.self_ty, inside(b)))).collect();
    if fmts.is_empty() && !calls.values().any(|seen| seen.contains("from_fn")) {
        return out;
    }
    let mut chancy: HashSet<String> = bodies.iter().filter(|(n, b)| *n != "fmt" && does(b)).map(|(n, _)| n.to_string()).collect();
    loop {
        let more: Vec<String> = calls.iter().filter(|(n, seen)| *n != "fmt" && !chancy.contains(*n) && seen.iter().any(|s| chancy.contains(s))).map(|(n, _)| n.clone()).collect();
        if more.is_empty() {
            break;
        }
        chancy.extend(more);
    }
    for (of, b) in fmts {
        let calls_one = |e: &&Expr| match &e.kind {
            ExprKind::Method(_, m, _, _) => chancy.contains(m),
            ExprKind::Path(path) => chancy.contains(&path.canon[path.canon.len() - 1]),
            _ => false,
        };
        if does(&b) || b.iter().any(calls_one) {
            out.insert(con_name(&strip(of)));
        }
    }
    if calls.iter().any(|(n, seen)| seen.contains("from_fn") && (chancy.contains(n) || n == "fmt")) {
        out.insert("FromFn".to_string());
    }
    out
}

// What a program calls if it can tell how much room a Vec has.
pub(super) const GROWN: [&str; 8] =
    ["capacity", "as_slices", "as_mut_slices", "from_raw_parts", "into_raw_parts", "from_parts", "into_parts", "spare_capacity_mut"];

// Without any of these, a list that is empty has never had room for anything.
const EMPTIES: [&str; 26] = [
    "with_capacity", "try_with_capacity", "reserve", "reserve_exact", "try_reserve", "try_reserve_exact", "clear", "pop", "pop_if", "pop_front", "pop_back", "remove", "swap_remove", "truncate", "drain", "retain",
    "retain_mut", "extract_if", "split_off", "append", "resize", "resize_with", "set_len", "splice", "clone_from", "clone_into",
];

// And what the templates of all that can tell are made of.
pub(super) const GROWS: [&str; 5] = ["Rust.capacity(", "Rust.raw_parts(", "Rust.list_from(", "Rust.string_from(", "Rust.spare("];

// What a function gives back, if it does nothing else.
fn only_value(f: &FnDef) -> Option<&Expr> {
    f.body.as_ref().filter(|b| b.stmts.is_empty()).and_then(|b| b.tail.as_deref())
}

fn names(e: &Expr, name: &str) -> bool {
    matches!(&e.kind, ExprKind::Path(p) if p.segs[p.segs.len() - 1] == name)
}

// Is it `self.cmp(other)`, or `Ord::cmp(self, other)`? The other one is all that is left to ask about.
fn asks_self(e: &Expr, name: &str, op: &str) -> bool {
    let me = |x: &Expr| matches!(&x.kind, ExprKind::Path(p) if p.is_self());
    let other = |x: &Expr| matches!(&x.kind, ExprKind::Path(p) if p.segs.len() == 1 && !p.is_self());
    match &e.kind {
        ExprKind::Method(x, m, _, args) => m == name && me(x) && args.len() == 1 && other(&args[0]),
        ExprKind::Call(f, args) => matches!(&f.kind, ExprKind::Path(p) if p.segs.len() > 1) && names(f, name) && args.len() == 2 && me(&args[0]) && other(&args[1]),
        ExprKind::Binary(o, x, y) => o == op && me(x) && other(y),
        _ => false,
    }
}

impl Gen {
    // Unless one of Ord and PartialOrd goes by the other, they may disagree, and std asks now this
    // one, now that one. The same goes for operators that are not made from partial_cmp and eq.
    pub(super) fn note_order(&mut self, p: &Program, t: &str, of: &str, fns: &[Rc<FnDef>]) {
        if of == "Clone" {
            self.own_clones.insert(t.to_string());
            self.boxes_clone = self.boxes_clone || t.starts_with("dyn ");
            if fns.iter().any(|f| f.name == "clone_from") {
                self.own_clone_from.insert(t.to_string());
            }
            return;
        }
        if of == "Ord" && fns.iter().any(|f| ["max", "min", "clamp"].contains(&f.name.as_str())) {
            self.own_max.insert(t.to_string());
        }
        if of == "PartialEq" {
            // `!self.eq(other)` is what it would be anyway.
            if fns.iter().any(|f| f.name == "ne" && !matches!(only_value(f).map(|e| &e.kind), Some(ExprKind::Unary(op, x)) if op == "!" && asks_self(x, "eq", "=="))) {
                self.own_ne.insert(t.to_string());
            }
            return;
        }
        if fns.iter().any(|f| ["lt", "le", "gt", "ge"].contains(&f.name.as_str())) {
            self.own_operators.insert(t.to_string());
        }
        let one = match of {
            "PartialOrd" => fns.iter().any(|f| f.name == "partial_cmp" && matches!(only_value(f).map(|e| &e.kind), Some(ExprKind::Call(some, x)) if names(some, "Some") && x.len() == 1 && asks_self(&x[0], "cmp", ""))),
            // `self.partial_cmp(other).unwrap()` is the same as long as there is always something in it. (A derived one goes by the fields,
            // whatever a cmp makes of its answer.)
            _ => {
                let unwrapped = |f: &FnDef| match only_value(f).map(|e| &e.kind) {
                    Some(ExprKind::Method(x, m, _, _)) => ["unwrap", "expect", "unwrap_or", "unwrap_or_else", "unwrap_or_default"].contains(&m.as_str()) && asks_self(x, "partial_cmp", ""),
                    _ => false,
                };
                let theirs = p.impls.iter().find(|im| con_name(&im.self_ty) == t && im.trait_ty.as_ref().is_some_and(|x| con_name(x) == "PartialOrd"));
                fns.iter().any(|f| f.name == "cmp" && unwrapped(f)) && theirs.is_some_and(|im| self.always_orders(im))
            }
        };
        if one { self.one_order.insert(t.to_string()) } else { self.own_order.insert(t.to_string()) };
    }

    // Is there an answer whatever this partial_cmp is asked? There is none for a NaN, or if it says `None`.
    fn always_orders(&self, im: &ImplDef) -> bool {
        let mut sure = im.generics.is_empty();
        for f in &im.fns {
            if let Some(b) = &f.body {
                walk_block(b, &mut |e| match &e.kind {
                    ExprKind::Path(p) => sure = sure && p.segs[p.segs.len() - 1] != "None",
                    ExprKind::Method(_, m, _, _) => sure = sure && ["cmp", "partial_cmp", "then", "then_with", "reverse", "map", "clone", "len", "as_str"].contains(&m.as_str()),
                    ExprKind::Try(_) | ExprKind::Macro(_, _) => sure = false,
                    _ => {}
                });
            }
        }
        let own = con_name(&im.self_ty);
        let by_hand = |n: &str| n != own && self.cx.impls.get("PartialOrd").is_some_and(|l| l.iter().any(|i| i.user && con_name(&i.self_ty) == n));
        let parts = |x: &Ty| if self.cx.is_user(&con_name(x)) { self.cx.field_types(x) } else { payload(x) };
        sure && !self.leads_to(&im.self_ty, &parts, &|x| is_float(&con_name(x)) || by_hand(&con_name(x)))
    }

    pub fn survey(&mut self, p: &Program) {
        let mut bodies: Vec<(&String, &Block, usize)> = Vec::new();
        let empty = Block { stmts: Vec::new(), tail: None };
        for f in &p.fns {
            bodies.push((&f.name, f.body.as_ref().unwrap_or(&empty), f.line));
        }
        let mut droppers = Vec::new();
        let mut hints = false;
        for im in &p.impls {
            let of = im.trait_ty.as_ref().map(con_name).unwrap_or_default();
            if of == "Iterator" && !is_lib_line(im.line) {
                hints = hints || im.fns.iter().any(|f| f.name == "size_hint" && f.body.as_ref().map(|b| !just_looks(b)).unwrap_or(false));
            }
            if (of == "Iterator" || of == "DoubleEndedIterator") && !is_lib_line(im.line) {
                let direct = ["next", "nth", "size_hint", "next_back", "nth_back"];
                let list = self.unseen_ways.entry(con_name(&im.self_ty)).or_default();
                for f in im.fns.iter().filter(|f| !direct.contains(&f.name.as_str()) && !crate::program::WAYS.contains(&f.name.as_str())) {
                    let body = f.body.as_ref();
                    if body.is_some_and(|b| b.stmts.is_empty() && b.tail.as_ref().is_some_and(|t| hands_on(&f.name, t))) {
                        continue;
                    }
                    let more = crate::program::UNSEEN.iter().find(|(name, _)| *name == f.name).map(|(_, by)| *by).unwrap_or(&[]);
                    list.push((f.name.clone(), f.name.clone()));
                    list.extend(more.iter().map(|by| (f.name.clone(), by.to_string())));
                }
            }
            self.own_iters = self.own_iters || of == "Iterator" && !is_lib_line(im.line);
            self.own_ways = self.own_ways || (of == "Iterator" || of == "DoubleEndedIterator") && im.fns.iter().any(|f| crate::program::WAYS.contains(&f.name.as_str()));
            if ["Ord", "PartialOrd", "PartialEq", "Clone"].contains(&of.as_str()) && !is_lib_line(im.line) {
                self.note_order(p, &con_name(&im.self_ty), &of, &im.fns);
            }
            if im.trait_ty.as_ref().map(|t| con_name(t) == "Drop").unwrap_or(false) {
                droppers.push(con_name(&im.self_ty));
            }
            for f in &im.fns {
                bodies.push((&f.name, f.body.as_ref().unwrap_or(&empty), f.line));
            }
        }
        for t in &p.traits {
            for f in &t.fns {
                if let Some(b) = &f.body {
                    bodies.push((&f.name, b, f.line));
                }
            }
        }
        let own: Vec<(&str, Vec<&Expr>)> = bodies.iter().filter(|(_, _, line)| !is_lib_line(*line)).map(|(n, b, _)| (n.as_str(), inside(b))).collect();
        self.audible = Loud::new(&own);
        for im in p.impls.iter().filter(|im| !is_lib_line(im.line)) {
            let of = im.trait_ty.as_ref().map(con_name).unwrap_or_default();
            let with = im.trait_ty.as_ref().and_then(|t| payload(t).first().map(con_name));
            if !self.cx.is_user(&con_name(&im.self_ty)) && with.is_some_and(|w| w != con_name(&im.self_ty)) {
                continue; // `impl PartialEq<Value> for String` says nothing of how two Strings compare
            }
            if ["Ord", "PartialOrd", "PartialEq"].contains(&of.as_str()) && im.fns.iter().any(|f| f.body.as_ref().map(|b| self.audible.hears(b)).unwrap_or(false)) {
                self.loud_order = true;
                self.loud_orders.insert(con_name(&im.self_ty));
            }
            if of == "Ord" || of == "PartialOrd" {
                let heard = self.loud_orders.contains(&con_name(&im.self_ty));
                self.odd_order = self.odd_order || heard || im.fns.iter().any(|f| (f.name == "cmp" || f.name == "partial_cmp") && !ranks_with_itself(f));
            }
            if of == "PartialEq" && im.fns.iter().any(|f| f.name == "eq" && !equals_itself(f)) || self.loud_orders.contains(&con_name(&im.self_ty)) {
                self.odd_eq.insert(con_name(&im.self_ty));
            }
        }
        // std's own functions neither count references nor recurse, so only the program matters.
        let mut calls: HashMap<String, HashSet<String>> = HashMap::new();
        let mut words: HashSet<String> = HashSet::new();
        let mut huge = false;
        let mut splices = false;
        let mut zipped = false;
        let mut futures = self.cx.defs.iter().any(|d| d.is_async && !is_lib_line(d.line));
        let mut noisy: HashSet<String> = HashSet::new();
        if self.unseen_ways.values().any(|list| !list.is_empty()) {
            // An `impl Iterator` is what a function gives back, on its own or in a Some, and nothing that is handed to one.
            for (_, b, _) in &bodies {
                walk_block(b, &mut |e| match &e.kind {
                    ExprKind::Method(_, _, _, args) => self.std_args.extend(args.iter().map(|a| a.id)),
                    ExprKind::Call(f, args) if !matches!(&f.kind, ExprKind::Path(p) if p.canon[p.canon.len() - 1].starts_with(|c: char| c.is_uppercase())) => self.std_args.extend(args.iter().map(|a| a.id)),
                    ExprKind::Closure(_, body, _) => {
                        self.std_args.insert(body.id);
                        if let ExprKind::Block(b) = &body.kind {
                            self.std_args.extend(b.tail.iter().map(|t| t.id));
                        }
                    }
                    _ => {}
                });
            }
        }
        for (name, b) in &own {
            let mut seen: HashSet<String> = HashSet::new();
            b.iter().for_each(|e| match &e.kind {
                ExprKind::Path(path) => {
                    for s in &path.canon {
                        if is_lib(s) {
                            words.insert(s.clone());
                        }
                    }
                    let last = &path.canon[path.canon.len() - 1];
                    if last == "get_mut" || last == "into_inner" {
                        words.insert(format!("::{}", last));
                    }
                    if path.canon.len() > 1 || !GROWN.contains(&last.as_str()) {
                        seen.insert(last.clone());
                    }
                    zipped = zipped || last == "zip";
                    if last == "stdout" || last == "stderr" {
                        noisy.insert(name.to_string());
                    }
                }
                ExprKind::Method(left, m, _, args) => {
                    seen.insert(m.clone());
                    if matches!(&left.kind, ExprKind::Method(_, by_ref, _, _) if by_ref == "by_ref") && !super::methods::ON_LOAN.contains(&m.as_str()) {
                        self.std_args.insert(left.id);
                    }
                    zipped = zipped || m == "zip" && !is_plain_chain(left);
                    splices = splices || m == "splice" && args.len() == 2 && !is_still(&args[1]);
                }
                ExprKind::Int(n, _) => huge = huge || n.len() > 10,
                ExprKind::Async(_, _) => futures = true,
                ExprKind::Unary(op, x) => huge = huge || op == "!" && !matches!(&x.kind, ExprKind::Method(_, _, _, _) | ExprKind::Call(_, _) | ExprKind::Path(_) | ExprKind::Field(_, _) | ExprKind::Macro(_, _)),
                ExprKind::Cast(x, t) => huge = huge || int_bits(&con_name(t)) > 32 && !matches!(&x.kind, ExprKind::Int(_, _) | ExprKind::Method(_, _, _, _)),
                ExprKind::Binary(op, _, _) => huge = huge || op == "<<",
                ExprKind::Assign(op, _, x) => huge = huge || op == "*=" || op == "<<=" || op == "=" && matches!(&x.kind, ExprKind::Binary(o, _, _) if o == "*"),
                ExprKind::Macro(m, _) if ["println", "print", "eprintln", "eprint", "dbg", "panic", "unreachable", "todo", "unimplemented"].contains(&m.as_str()) => {
                    noisy.insert(name.to_string());
                }
                ExprKind::Call(f, _) => {
                    let named = match &f.kind {
                        ExprKind::Path(_) => true,
                        _ => false,
                    };
                    if !named {
                        seen.insert("borrow_mut".to_string());
                    }
                }
                _ => {}
            });
            words.extend(seen.iter().cloned());
            calls.entry(name.to_string()).or_insert_with(HashSet::new).extend(seen);
        }
        self.unseen_ways.values_mut().for_each(|list| list.retain(|(_, by)| words.contains(by)));
        // What `zip` calls once more than it uses, if its left side is longer.
        self.zips = zipped && own.iter().any(|(_, b)| {
            b.iter().any(|e| matches!(&e.kind, ExprKind::Method(_, m, _, args) if (m == "map" || m == "inspect") && args.len() == 1 && self.audible.is_heard(&args[0])))
        });
        let mine: Vec<String> = calls.keys().cloned().collect();
        // Holding on to stdout only matters if there is another thread to keep out.
        if words.contains("lock") && ["spawn", "spawn_scoped"].iter().any(|w| words.contains(*w)) && words.iter().any(|w| w.ends_with("stdout") || w.ends_with("stderr")) {
            words.insert("held stream".to_string());
        }
        if (words.contains("lock") || words.contains("lines")) && ["spawn", "spawn_scoped"].iter().any(|w| words.contains(*w)) && words.iter().any(|w| w.ends_with("stdin")) {
            words.insert("held stdin".to_string());
        }
        let drops = droppers.iter().any(|d| !is_lib(d) || makers(d).iter().any(|m| words.contains(*m)));
        self.sinks = p.impls.iter().any(|im| !is_lib_line(im.line) && im.trait_ty.as_ref().map(|t| con_name(t) == "std::fmt::Write").unwrap_or(false));
        self.fails = words.contains("FmtError");
        self.streams = self.sinks || self.fails;
        while !noisy.contains("fmt") {
            let more: Vec<String> = calls.iter().filter(|(n, seen)| !noisy.contains(*n) && seen.iter().any(|s| noisy.contains(s))).map(|(n, _)| n.clone()).collect();
            if more.is_empty() {
                break;
            }
            noisy.extend(more);
        }
        self.interrupts = noisy.contains("fmt");
        self.spawns = words.contains("spawn") || words.contains("spawn_scoped");
        self.brittle = whose_fmt(p, &calls, &own, &stumbles);
        self.noisy = whose_fmt(p, &calls, &own, &sounds);
        let channel = words.contains("channel") || words.contains("sync_channel");
        self.counts = ["unwrap_or_clone", "increment_strong_count", "decrement_strong_count", "from_raw", "downgrade", "new_cyclic", "strong_count", "try_unwrap", "make_mut", "::get_mut", "::into_inner"].iter().any(|w| words.contains(*w));
        self.asks_error = ["downcast_ref", "downcast_mut", "downcast", "is"].iter().any(|w| words.contains(*w));
        self.asks_size = words.contains("size_hint") || words.contains("capacity");
        // Whether a collect() reuses the memory of the Vec it came from is a matter of capacities, too.
        let hints = hints || (words.contains("as_ptr") || words.contains("as_mut_ptr")) && words.contains("into_iter") && words.contains("collect");
        self.asks_capacity = hints || self.found.is_known_for_all("rings") || GROWN.iter().any(|w| words.contains(*w)) || self.cx.sigs.iter().any(|s| GROWS.iter().any(|w| s.rb.contains(*w)) && words.contains(&s.name));
        self.empties = EMPTIES.iter().any(|w| words.contains(*w));
        self.huge = huge || words.iter().any(|w| ["MAX", "MIN", "pow", "parse", "finish", "from_str", "from_str_radix", "to_bits", "reverse_bits", "swap_bytes"].contains(&w.as_str()) || w.starts_with("wrapping_") || w.starts_with("overflowing_") || w.starts_with("rotate_") || w.starts_with("from_ne_") || w.starts_with("from_le_") || w.starts_with("from_be_"));
        self.clones = words.contains("clone") || words.contains("cycle");
        self.polls = words.contains("poll");
        self.catches = ["catch_unwind", "join", "lock"].iter().any(|w| words.contains(*w));
        self.leaps = ["nth", "skip", "step_by", "advance_by"].iter().any(|w| words.contains(*w));
        self.destructors = drops;
        // Whatever in std hands out a guard, and a Once, which is taken while it runs.
        let mut guards: HashSet<&str> = ["call_once", "call_once_force"].into();
        guards.extend(self.cx.sigs.iter().zip(&self.cx.defs).filter(|(s, d)| (!s.user || is_lib_line(d.line)) && has_inside(&s.ret, &|t| con_name(t).ends_with("Guard") || is_guard(&con_name(t)))).map(|(s, _)| s.name.as_str()));
        let guarded = calls.values().any(|seen| seen.iter().any(|m| guards.contains(m.as_str())));
        // A guard in a trait object, a closure or a future goes with that: see `keep_guard`.
        self.any_drop = drops || self.counts || channel || splices || guarded && (futures || self.found.is_known_for_all("kept guards"));
        self.tracks = self.any_drop || guarded;
        self.leaks = words.contains("forget") || words.contains("ManuallyDrop");
        self.splices = splices || drops || self.leaks;
        self.numbers = words.contains("zip");
        if self.any_drop {
            self.risky = find_risky(&own);
        }
        for b in BORROWS {
            self.loud.insert(b.to_string());
        }
        self.spread_loud(&calls);
        // Nor does an operator say that it calls something, which matters if the program's own borrows.
        if UNSAID.iter().any(|f| self.loud.contains(*f)) {
            for (name, b) in &own {
                let mut seen: HashSet<&str> = HashSet::new();
                b.iter().for_each(|e| match &e.kind {
                    ExprKind::Path(_) | ExprKind::Method(_, _, _, _) | ExprKind::Field(_, _) | ExprKind::Str(_) | ExprKind::Ref(_, _) => {} // most of them
                    ExprKind::Format(_) => {
                        seen.insert("fmt");
                    }
                    ExprKind::Binary(op, _, _) => seen.extend(operators(op)),
                    ExprKind::Assign(op, _, _) if op != "=" => seen.extend(operators(op)),
                    ExprKind::Macro(name, _) if name.contains("assert_") => seen.extend(["eq", "fmt"]),
                    ExprKind::Unary(op, _) => seen.extend([if op == "-" { "neg" } else if op == "!" { "not" } else { "deref" }]),
                    ExprKind::Index(_, _) => seen.extend(["index", "index_mut"]),
                    ExprKind::For(_, _, _, _) => seen.extend(["next", "into_iter"]),
                    _ => {}
                });
                calls.get_mut(*name).unwrap().extend(seen.into_iter().map(|s| s.to_string()));
            }
            self.spread_loud(&calls);
        }
        // Anything that can reach itself may go deep; Ruby's default stack is far smaller than Rust's.
        for start in &mine {
            let mut todo = vec![start.clone()];
            let mut seen: HashSet<String> = HashSet::new();
            while let Some(n) = todo.pop() {
                if let Some(next) = calls.get(&n) {
                    for m in next {
                        if m == start {
                            self.recursive = true;
                        }
                        if calls.contains_key(m) && seen.insert(m.clone()) {
                            todo.push(m.clone());
                        }
                    }
                }
            }
            if self.recursive {
                break;
            }
        }
        // So may what is derived for a type that holds more of itself, and dropping it.
        self.recursive = self.recursive || holds_itself(p);
        // A pretend function that stands for each type's generated `drop_fields`.
        let f = FnDef {
            name: "drop_fields".to_string(),
            generics: Vec::new(),
            self_kind: SelfKind::Value,
            self_is_mut: false,
            params: Vec::new(),
            ret: unit(),
            body: None,
            rb: String::new(),
            wheres: Vec::new(),
            has_closure: false,
            closures: Vec::new(),
            is_async: false,
            is_const: false,
            needs_sized: false,
            self_ty: None, pins: 0, rest: None,
            line: 0,
            foreign: false,
            scope: Within::default(),
            tracked: false, keeps_panics: false,
            seen_in: None,
            col: 0,
            path: String::new(),
            at: String::new(),
            early: 0,
            home: String::new(),
            quiet: (0, 0),
        };
        let f = Rc::new(f);
        self.cx.open(&Vec::new(), &Ty::Param("Self".to_string()));
        self.glue = self.cx.add_sig(&f, "=glue", "", &Vec::new(), &Vec::new(), true, false);
        self.cx.rnames[self.glue] = "drop_fields".to_string();
        self.cloner = self.cx.add_sig(&f, "=glue", "", &Vec::new(), &Vec::new(), true, false);
        self.cx.rnames[self.cloner] = "deep_dup".to_string();
        self.copier = self.cx.add_sig(&f, "=glue", "", &Vec::new(), &Vec::new(), true, false);
        self.cx.rnames[self.copier] = "bit_dup".to_string();
        self.iterer = self.cx.add_sig(&f, "=glue", "", &Vec::new(), &Vec::new(), true, false);
        self.cx.rnames[self.iterer] = "iterated".to_string();
    }

    // Whoever calls something that may borrow a RefCell may do so.
    fn spread_loud(&mut self, calls: &HashMap<String, HashSet<String>>) {
        loop {
            let mut changed = false;
            for (name, seen) in calls {
                if !self.loud.contains(name) && seen.iter().any(|s| self.loud.contains(s)) {
                    self.loud.insert(name.clone());
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
    }
}
