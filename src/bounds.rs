// What can be said about numbers before the program runs. `x % 10 + 1` fits into any type, `i + 1` does
// where `i < n` was just asked, and `list[i]` needs no check inside of `for i in 0..list.len()`: such
// things are written without the checks that they would otherwise need. When in doubt, there is nothing to say.
use crate::ast::*;
use crate::codegen::Gen;
use crate::infer::*;
use crate::names::*;
use crate::parser::int_value;
use std::collections::HashMap;

// From the least to the greatest it can be.
pub type Span = (i128, i128);

// Variables go by the ids of the patterns that made them.
#[derive(Clone, Default)]
pub struct Known {
    spans: HashMap<usize, Span>,
    counts: HashMap<usize, usize>, // `n`, after `let n = list.len();`
    within: Vec<(usize, i128, usize)>, // `i + 2 < list.len()`: i, 2 and list
    told: HashMap<usize, (Span, Option<usize>)>, // parameters of closures that are about to be bound: `(0..9).map(|i| ..)`
}

const MOST_ITEMS: i128 = (1 << 63) - 1;
// Nobody lives to count to this one by one, at ten nanoseconds each.
const MOST_TURNS: i128 = 1 << 56;
// What gives some of the items of an iterator, as they are.
const PASS_ON: [&str; 9] = ["rev", "filter", "skip", "take", "step_by", "skip_while", "take_while", "inspect", "fuse"];

pub fn type_span(n: &str) -> Option<Span> {
    match (is_int(n), int_bits(n), is_signed(n)) {
        (false, _, _) | (_, 128, false) => None,
        (_, 128, true) => Some((i128::MIN, i128::MAX)),
        (_, bits, true) => Some((-(1 << (bits - 1)), (1 << (bits - 1)) - 1)),
        (_, bits, false) => Some((0, (1 << bits) - 1)),
    }
}

fn corners(a: Span, b: Span, f: fn(i128, i128) -> Option<i128>) -> Option<Span> {
    let all = [f(a.0, b.0)?, f(a.0, b.1)?, f(a.1, b.0)?, f(a.1, b.1)?];
    Some((*all.iter().min().unwrap(), *all.iter().max().unwrap()))
}

// What comes out if there is no end to the numbers.
pub fn spanned(op: &str, a: Span, b: Span) -> Option<Span> {
    if a.0 > a.1 || b.0 > b.1 {
        return None; // where it never gets to
    }
    let bits = |n: i128| (1i128 << (128 - n.leading_zeros()).min(126)) - 1;
    match op {
        "+" => Some((a.0.checked_add(b.0)?, a.1.checked_add(b.1)?)),
        "-" => Some((a.0.checked_sub(b.1)?, a.1.checked_sub(b.0)?)),
        "*" => corners(a, b, i128::checked_mul),
        "/" if a.0 >= 0 && b.0 > 0 => Some((a.0 / b.1, a.1 / b.0)),
        "%" if a.0 >= 0 && b.0 > 0 => Some((0, a.1.min(b.1 - 1))),
        "%" if b.0 > 0 => Some((a.0.max(1 - b.1), a.1.max(0).min(b.1 - 1))),
        "&" if a.0 >= 0 && b.0 >= 0 => Some((0, a.1.min(b.1))),
        "&" if b.0 >= 0 => Some((0, b.1)),
        "&" if a.0 >= 0 => Some((0, a.1)),
        "|" | "^" if a.0 >= 0 && b.0 >= 0 && a.1.max(b.1) < 1 << 100 => Some((0, bits(a.1.max(b.1)))),
        "<<" if a.0 >= 0 && b.0 >= 0 && b.1 < 64 && a.1 < 1 << 60 => Some((a.0 << b.0, a.1 << b.1)),
        ">>" if a.0 >= 0 && b.0 >= 0 && b.1 < 64 => Some((a.0 >> b.1, a.1 >> b.0)),
        _ => None,
    }
}

pub fn covers(outer: Span, inner: Span) -> bool {
    outer.0 <= inner.0 && inner.1 <= outer.1
}

// Changes no variable while it is worked out, at first sight.
pub fn calm(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Path(_) | ExprKind::Int(_, _) | ExprKind::Str(_) | ExprKind::Char(_) | ExprKind::Bool(_) | ExprKind::Float(_) => true,
        ExprKind::Field(a, _) | ExprKind::Cast(a, _) | ExprKind::Unary(_, a) | ExprKind::Ref(false, a) => calm(a),
        ExprKind::Index(a, b) | ExprKind::Binary(_, a, b) => calm(a) && calm(b),
        ExprKind::Method(a, _, _, args) | ExprKind::Call(a, args) => calm(a) && args.iter().all(calm),
        _ => false,
    }
}

// (What macros made has names of its own, `x#12`, which may still mean an `x` out there.)
fn plain(name: &str) -> &str {
    name.split('#').next().unwrap_or(name)
}

fn variable(e: &Expr) -> Option<&str> {
    match &e.kind {
        ExprKind::Path(p) if p.segs.len() == 1 => Some(&p.segs[0]),
        _ => None,
    }
}

// The variables that an assignment to this changes as a whole.
fn targets<'a>(e: &'a Expr, out: &mut Vec<&'a str>) {
    match &e.kind {
        ExprKind::Tuple(items) | ExprKind::Array(items, _) => items.iter().for_each(|x| targets(x, out)),
        _ => out.extend(variable(e)),
    }
}

// Could this change the variable other than by an assignment that is seen on the way?
fn slips(e: &Expr, name: &str) -> bool {
    const LOOKS: [&str; 18] = [
        "min", "max", "abs", "pow", "cmp", "clamp", "rotate_left", "rotate_right", "count_ones", "leading_zeros", "trailing_zeros", "is_power_of_two", "div_ceil", "is_multiple_of", "to_string",
        "clone", "to_le_bytes", "to_be_bytes",
    ];
    let is = |x: &Expr| variable(x).is_some_and(|x| plain(x) == plain(name));
    let mut found = false;
    let lets = |b: &Block| b.stmts.iter().any(|s| matches!(s, Stmt::Let(_, _, Some(x), _) if is(x)));
    walk(e, &mut |x| {
        found = found || match &x.kind {
            ExprKind::Ref(true, a) => is(a),
            ExprKind::Method(a, m, _, _) => is(a) && !LOOKS.contains(&m.as_str()) && !["wrapping_", "checked_", "saturating_", "overflowing_"].iter().any(|p| m.starts_with(p)),
            ExprKind::Match(a, _) | ExprKind::Let(_, a) => is(a),
            ExprKind::Closure(_, body, _) => assigns(body, name),
            ExprKind::Block(b) | ExprKind::Loop(_, b) | ExprKind::Labeled(_, b) | ExprKind::While(_, _, b) | ExprKind::For(_, _, _, b) | ExprKind::If(_, b, _) => lets(b),
            ExprKind::Async(_, _) | ExprKind::Macro(_, _) => {
                let mut there = false;
                if !matches!(&x.kind, ExprKind::Macro(m, _) if ["println", "print", "eprintln", "eprint", "panic", "format", "write", "writeln", "matches", "vec"].contains(&m.as_str())) {
                    walk(x, &mut |y| there = there || is(y));
                }
                there
            }
            _ => false,
        }
    });
    found
}

fn slips_in(b: &Block, name: &str) -> bool {
    b.stmts.iter().any(|s| match s {
        Stmt::Let(_, _, init, els) => init.as_ref().is_some_and(|x| variable(x).is_some_and(|x| plain(x) == plain(name)) || slips(x, name)) || els.as_ref().is_some_and(|b| slips_in(b, name)),
        Stmt::Expr(x) => slips(x, name),
    }) || b.tail.as_ref().is_some_and(|x| slips(x, name))
}

fn assigns(e: &Expr, name: &str) -> bool {
    let mut found = false;
    walk(e, &mut |x| {
        if let ExprKind::Assign(_, to, _) = &x.kind {
            let mut all = Vec::new();
            targets(to, &mut all);
            found = found || all.iter().any(|x| plain(x) == plain(name));
        }
    });
    found
}

impl Gen {
    // What a number can be at this point.
    pub fn span(&self, e: &Expr) -> Option<Span> {
        let n = match self.own_ty(e) {
            Ty::Con(n, _) if is_int(&n) => n,
            _ => return None,
        };
        let whole = type_span(&n)?;
        let within = |s: Option<Span>| Some(s.map_or(whole, |s| if covers(whole, s) { s } else { whole }));
        match &e.kind {
            ExprKind::Int(text, _) => {
                let v = int_value(text);
                if v > whole.1 as u128 { None } else { Some((v as i128, v as i128)) }
            }
            ExprKind::Path(p) => {
                if let Some((at, _)) = variable(e).and_then(|name| self.declared(name)) {
                    return Some(self.known.spans.get(&at).copied().unwrap_or(whole));
                }
                within(if self.is_static(p) || variable(e).is_some_and(|x| self.name_of(x).is_some()) { None } else { self.cx.constant_if_plain(e, false).map(|v| (v, v)) })
            }
            _ if self.cx.calls.contains_key(&e.id) => if calm(e) { Some(whole) } else { None },
            ExprKind::Unary(op, a) if op == "-" && calm(a) => within(self.span(a).and_then(|s| spanned("-", (0, 0), s))),
            ExprKind::Cast(a, _) => {
                if !calm(a) {
                    return None;
                }
                within(self.span_before(a))
            }
            // `usize::from(byte)`
            ExprKind::Call(f, args) if args.len() == 1 && calm(e) && self.cx.calls.get(&f.id).is_some_and(|c| self.is_from(c)) => within(self.span_before(&args[0])),
            ExprKind::Binary(op, a, b) => {
                let (x, y) = (self.span(a)?, self.span(b)?);
                within(spanned(op, x, y))
            }
            ExprKind::Method(a, name, _, args) if calm(e) && !self.is_own_method(e) => within(match (name.as_str(), args.len()) {
                ("len", 0) => if self.counted(&self.ty(a)) { Some((0, MOST_ITEMS)) } else { None },
                ("count_ones" | "count_zeros" | "leading_zeros" | "trailing_zeros", 0) => Some((0, 128)),
                ("min", 1) => self.span(a).zip(self.span(&args[0])).map(|(x, y)| (x.0.min(y.0), x.1.min(y.1))),
                ("into", 0) => self.span_before(a),
                ("max", 1) => self.span(a).zip(self.span(&args[0])).map(|(x, y)| (x.0.max(y.0), x.1.max(y.1))),
                _ => None,
            }),
            _ => if calm(e) { Some(whole) } else { None },
        }
    }

    // What a number can be that is made of this, if nothing gets lost.
    fn span_before(&self, e: &Expr) -> Option<Span> {
        match con_name(&self.own_ty(e)).as_str() {
            "bool" => Some((0, 1)),
            "char" => Some((0, 0x10ffff)),
            _ => self.span(e),
        }
    }

    fn is_from(&self, c: &Callee) -> bool {
        let sig = &self.cx.sigs[c.sig];
        !sig.user && sig.name == "from"
    }

    // Something with a length that memory limits. (Of `()` there can be more.)
    fn counted(&self, t: &Ty) -> bool {
        let n = con_name(t);
        ["str", "String"].contains(&n.as_str()) || (is_slice(t) || ["Vec", "Array", "VecDeque"].contains(&n.as_str())) && payload(t).first().is_some_and(|x| !is_unit(&self.cx.full(x)))
    }

    // Is the result of this in its type, whatever the numbers are?
    pub fn is_safe(&self, op: &str, a: &Expr, b: &Expr) -> bool {
        if !["+", "-", "*", "<<", "/", "%"].contains(&op) {
            return false;
        }
        let whole = type_span(&con_name(&self.ty(a)));
        let (Some(x), Some(y), Some(whole)) = (self.span(a), self.span(b), whole) else {
            return false;
        };
        if op == "<<" && y.1 >= int_bits(&con_name(&self.ty(a))) as i128 {
            return false;
        }
        // In Ruby, `/` and `%` of negative numbers are something else.
        (!["/", "%"].contains(&op) || x.0 >= 0 && y.0 > 0) && spanned(op, x, y).is_some_and(|s| covers(whole, s))
    }

    // `x & (1 << n) != 0` and `(x >> n) & 1`: x and n, if that is one of the bits of x.
    pub fn one_bit<'a>(&self, e: &'a Expr) -> Option<(&'a Expr, &'a Expr)> {
        let ExprKind::Binary(op, a, b) = &e.kind else { return None };
        let (x, n) = match (op.as_str(), &a.kind, &b.kind) {
            ("&", ExprKind::Binary(shift, x, n), ExprKind::Int(one, _)) if shift == ">>" && int_value(one) == 1 => (x, n),
            ("==" | "!=", ExprKind::Binary(and, x, m), ExprKind::Int(zero, _)) if and == "&" && int_value(zero) == 0 => match &m.kind {
                ExprKind::Binary(shift, one, n) if shift == "<<" && matches!(&one.kind, ExprKind::Int(one, _) if int_value(one) == 1) && !self.cx.calls.contains_key(&m.id) => (x, n),
                _ => return None,
            },
            _ => return None,
        };
        let (of, at) = (con_name(&self.own_ty(x)), self.span(n)?);
        let plain = is_int(&of) && calm(n) && ![e, a].iter().any(|e| self.cx.calls.contains_key(&e.id));
        if plain && at.0 >= 0 && at.1 < int_bits(&of) as i128 { Some((x, n)) } else { None }
    }

    // Is there an operation in it that may panic?
    pub fn overflows(&self, e: &Expr) -> bool {
        let mut found = false;
        walk(e, &mut |x| {
            found = found || match &x.kind {
                ExprKind::Binary(op, a, b) => ["+", "-", "*", "/", "%", "<<", ">>"].contains(&op.as_str()) && is_int(&con_name(&self.ty(a))) && !self.is_safe(op, a, b),
                ExprKind::Index(list, i) => !self.is_there(list, i),
                _ => false,
            }
        });
        found
    }

    // `list`, if nothing can change its length as long as there is this variable.
    fn fixed_list(&self, e: &Expr) -> Option<usize> {
        let (at, is_mut) = self.declared(variable(e)?)?;
        let fixed = match self.own_ty(e) {
            Ty::RefMut(t) => is_slice(&t) || con_name(&t) == "Array",
            Ty::Ref(t) => is_slice(&t) || ["Vec", "Array"].contains(&con_name(&t).as_str()),
            t => ["Vec", "Array"].contains(&con_name(&t).as_str()),
        };
        if is_mut || !fixed { None } else { Some(at) }
    }

    // The list whose length this is.
    fn count_of(&self, e: &Expr) -> Option<usize> {
        match &e.kind {
            ExprKind::Method(list, name, _, args) if name == "len" && args.is_empty() && !self.is_own_method(e) => self.fixed_list(list),
            _ => self.known.counts.get(&self.declared(variable(e)?)?.0).copied(),
        }
    }

    // `i` or `i + 2`
    fn offset(&self, e: &Expr) -> Option<(usize, i128)> {
        match &e.kind {
            ExprKind::Binary(op, a, b) if op == "+" => match &b.kind {
                ExprKind::Int(text, _) => Some((self.offset(a)?.0, self.offset(a)?.1 + i128::try_from(int_value(text)).ok().filter(|n| *n < 1 << 60)?)),
                _ => None,
            },
            _ => {
                let at = self.declared(variable(e)?)?.0;
                if is_int(&con_name(&self.own_ty(e))) && !matches!(self.own_ty(e), Ty::Ref(_) | Ty::RefMut(_)) { Some((at, 0)) } else { None }
            }
        }
    }

    // Is there surely something at `list[i]`?
    pub fn is_there(&self, list: &Expr, i: &Expr) -> bool {
        if let (Ty::Con(n, args), Some(at)) = (self.ty(list), self.span(i)) {
            if n == "Array" && con_name(&self.cx.full(&args[1])).trim_start_matches('#').parse::<i128>().is_ok_and(|n| at.0 >= 0 && at.1 < n) {
                return true;
            }
        }
        if con_name(&self.own_ty(i)) != "usize" {
            return false;
        }
        match (self.fixed_list(list), self.offset(i)) {
            (Some(list), Some((at, more))) => self.known.within.iter().any(|(i, n, l)| *i == at && *l == list && more <= *n),
            _ => false,
        }
    }

    // ---- learning ----

    // `let x = value;`, before the variable is there.
    pub fn told_of(&self, p: &Pat, value: &Option<Expr>) -> Option<(Span, Option<usize>)> {
        match (&p.kind, value) {
            (PatKind::Bind(_, false, RefKind::Move, None), Some(e)) => Some((self.span(e)?, self.count_of(e))),
            _ => None,
        }
    }

    pub fn learn_let(&mut self, p: &Pat, told: Option<(Span, Option<usize>)>) {
        if let Some((span, count)) = told {
            self.known.spans.insert(p.id, span);
            if let Some(list) = count {
                self.known.counts.insert(p.id, list);
            }
        }
    }

    // A new variable, or one from another copy of the same function.
    pub fn is_new(&mut self, at: usize) {
        self.known.spans.remove(&at);
        self.known.counts.remove(&at);
        self.known.within.retain(|(i, _, list)| *i != at && *list != at);
    }

    pub fn mark(&self) -> (Known, usize) {
        (self.known.clone(), self.changed.len())
    }

    // Forgets what was only true in some part of the program that is over now.
    pub fn back_to(&mut self, mark: (Known, usize)) {
        self.known = mark.0;
        for at in self.changed[mark.1..].to_vec() {
            self.is_new(at);
        }
    }

    pub fn assigned_to(&mut self, e: &Expr) {
        let mut all = Vec::new();
        targets(e, &mut all);
        for name in all {
            if let Some((at, _)) = self.declared(name) {
                self.is_new(at);
                self.changed.push(at);
            }
        }
    }

    // What comes will run again after what it does itself.
    pub fn enter_loop(&mut self, e: &Expr) {
        if self.known.spans.is_empty() && self.known.within.is_empty() {
            return;
        }
        let mut all = Vec::new();
        walk(e, &mut |x| {
            if let ExprKind::Assign(_, to, _) = &x.kind {
                all.push(to.as_ref().clone());
            }
        });
        for to in all {
            self.assigned_to(&to);
        }
    }

    // For the part of the program that only runs if this holds. (Not for places: what is behind a reference may change.)
    pub fn learn(&mut self, cond: &Expr, part: &Expr) {
        self.learn_that(cond, true, &|name| slips(part, name));
    }

    // Where it does not hold: the `else`.
    pub fn learn_not(&mut self, cond: &Expr, part: &Expr) {
        self.learn_that(cond, false, &|name| slips(part, name));
    }

    // After `if i >= n { return; }`, for the rest of the block.
    pub fn learn_from(&mut self, e: &Expr, rest: &Block) {
        if let ExprKind::If(cond, then, None) = &e.kind {
            let last = match (&then.tail, then.stmts.last()) {
                (Some(x), _) => Some(x.as_ref()),
                (_, Some(Stmt::Expr(x))) => Some(x),
                _ => None,
            };
            if last.is_some_and(|x| self.cx.expr_diverges(x)) {
                self.learn_that(cond, false, &|name| slips_in(rest, name));
            }
        }
    }

    fn learn_that(&mut self, cond: &Expr, holds: bool, slips: &dyn Fn(&str) -> bool) {
        let ExprKind::Binary(op, a, b) = &cond.kind else {
            return;
        };
        if op == if holds { "&&" } else { "||" } {
            self.learn_that(a, holds, slips);
            return self.learn_that(b, holds, slips);
        }
        if self.cx.calls.contains_key(&cond.id) || !calm(a) || !calm(b) {
            return;
        }
        let op = match (op.as_str(), holds) {
            (op, true) => op,
            ("<", _) => ">=",
            ("<=", _) => ">",
            (">", _) => "<=",
            (">=", _) => "<",
            ("==", _) => "!=",
            _ => return,
        };
        let (op, a, b) = match op {
            ">" => ("<", b, a),
            ">=" => ("<=", b, a),
            "<" | "<=" | "!=" => (op, a, b),
            _ => return,
        };
        let (Some(x), Some(y)) = (self.span(a), self.span(b)) else {
            return;
        };
        let least = (op == "<") as i128;
        // `i + 8 <= n` says little if that may have gone round.
        if self.unchecked && !matches!((&a.kind, &b.kind), (ExprKind::Path(_) | ExprKind::Int(_, _) | ExprKind::Method(_, _, _, _), _)) {
            return;
        }
        let steady = |me: &Gen, e: &Expr| match variable(e) {
            Some(name) => me.declared(name).is_some_and(|(_, is_mut)| !is_mut || !slips(name)),
            None => false,
        };
        let inner = |e: &Expr| match &e.kind {
            ExprKind::Binary(_, a, _) => a.as_ref().clone(),
            _ => e.clone(),
        };
        if op == "!=" {
            // `n != 0`
            if let (Some((at, 0)), true, (0, 0)) = (self.offset(a), x.0 == 0, y) {
                if steady(self, a) {
                    self.known.spans.insert(at, (1, x.1));
                }
            }
            return;
        }
        if let (Some((at, more)), true) = (self.offset(a), steady(self, &inner(a))) {
            let old = self.span(&inner(a)).unwrap_or(x);
            self.known.spans.insert(at, (old.0, old.1.min(y.1 - least - more)));
            if let (Some(list), true) = (self.count_of(b), con_name(&self.own_ty(a)) == "usize") {
                self.known.within.push((at, more + least - 1, list));
            }
        }
        if let (Some((at, 0)), true) = (self.offset(b), steady(self, b)) {
            self.known.spans.insert(at, (y.0.max(x.0 + least), y.1));
        }
    }

    // `for i in 0..n`
    pub fn learn_range(&mut self, p: &Pat, span: Option<Span>, list: Option<usize>) {
        let Some(span) = span else { return };
        match &p.kind {
            PatKind::Bind(_, false, RefKind::Move, None) => {
                self.known.spans.insert(p.id, span);
                if let Some(list) = list {
                    self.known.within.push((p.id, 0, list));
                }
            }
            // `for (i, x) in list.iter().enumerate()`: see `range_told`.
            PatKind::Tuple(ps) if ps.len() == 2 => self.learn_range(&ps[0], Some(span), list),
            _ => {}
        }
    }

    // `(0..n).map(|i| ..)`, `(0..n).filter(|&i| ..)`
    pub fn tell_closure(&mut self, name: &str, recv: &Expr, args: &Vec<Expr>) {
        const TAKERS: [&str; 16] = [
            "map", "for_each", "filter", "filter_map", "flat_map", "any", "all", "find", "find_map", "position", "map_while", "take_while", "skip_while", "inspect", "partition", "try_for_each",
        ];
        let Some(ExprKind::Closure(params, _, _)) = args.last().map(|a| &a.kind) else { return };
        if params.len() != 1 || !TAKERS.contains(&name) {
            return;
        }
        let p = match &params[0].pat.kind {
            PatKind::Ref(p) => p,
            _ => &params[0].pat,
        };
        if !matches!(&p.kind, PatKind::Bind(_, false, RefKind::Move, None)) {
            return;
        }
        if let (Some(span), list) = self.range_told(recv, false) {
            self.known.told.insert(p.id, (span, list));
        }
    }

    pub fn is_bound(&mut self, at: usize) {
        self.is_new(at);
        if let Some((span, list)) = self.known.told.get(&at).copied() {
            self.known.spans.insert(at, span);
            if let Some(list) = list {
                self.known.within.push((at, 0, list));
            }
        }
    }

    fn starts_as_range(&self, it: &Expr) -> bool {
        match &it.kind {
            ExprKind::Method(x, name, _, _) if PASS_ON.contains(&name.as_str()) => self.starts_as_range(x),
            ExprKind::Range(_, _, _) => true,
            _ => false,
        }
    }

    // `walks`: whoever has one of these had all those before it. A `rev()` or `skip(n)` takes a shorter way, and so may whoever a
    // closure's results go to.
    pub fn range_told(&self, it: &Expr, walks: bool) -> (Option<Span>, Option<usize>) {
        match &it.kind {
            ExprKind::Method(range, name, _, _) if PASS_ON.contains(&name.as_str()) && !self.is_own_method(it) => {
                let counted = matches!(&range.kind, ExprKind::Method(_, inner, _, _) if inner == "enumerate" || PASS_ON.contains(&inner.as_str()));
                // (Not all the way down to an `enumerate()`: there may be a `rev` in between.)
                if counted && !self.starts_as_range(range) { (None, None) } else { self.range_told(range, walks && !["rev", "skip", "step_by"].contains(&name.as_str())) }
            }
            // It has been counted from 0, one by one. Whoever skips some of them or starts at the other end does not end up here.
            ExprKind::Method(_, name, _, args) if name == "enumerate" && args.is_empty() && !self.is_own_method(it) => (Some((0, MOST_TURNS)), None),
            ExprKind::Range(Some(a), Some(b), incl) => {
                let (Some(x), Some(y)) = (self.span(a), self.span(b)) else {
                    return (None, None);
                };
                let last = y.1 - !*incl as i128;
                let last = if walks { last.min(x.1.saturating_add(MOST_TURNS)) } else { last };
                // (An empty one has no items, whatever is said about them.)
                (Some((x.0, last.max(x.0))), if *incl || con_name(&self.own_ty(a)) != "usize" { None } else { self.count_of(b) })
            }
            _ => (None, None),
        }
    }
}
