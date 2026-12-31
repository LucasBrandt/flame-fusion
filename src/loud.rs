// Which functions do more than compute? Asked about comparisons and sort keys: if one can be heard,
// it matters how often it runs, and on what. This goes by names, before any types are known, so it
// takes some things for loud that are not. What it does not know is loud.

use crate::ast::*;
use std::collections::HashMap;

// std's, that only look or make something new. Panicking is not counted for unwrap and expect.
const QUIET: [&str; 121] = [
    "cmp", "partial_cmp", "total_cmp", "then", "then_with", "then_some", "reverse", "is_lt", "is_gt", "is_le", "is_ge", "is_eq", "is_ne", "eq", "ne", "lt", "le", "gt", "ge", "max", "min",
    "clamp", "len", "is_empty", "unwrap", "unwrap_or", "unwrap_or_default", "unwrap_or_else", "expect", "is_some", "is_none", "is_ok", "is_err", "ok", "err", "and_then", "or_else", "or", "and",
    "map", "map_or", "map_or_else", "is_some_and", "ok_or", "clone", "cloned", "copied", "to_string", "to_owned", "to_vec", "into", "as_str", "as_bytes", "as_slice", "as_ref", "as_deref", "borrow",
    "abs", "signum", "pow", "powi", "sqrt", "floor", "ceil", "round", "trunc", "is_nan", "to_bits", "abs_diff", "rem_euclid", "div_euclid", "count_ones", "leading_zeros", "trailing_zeros", "iter",
    "into_iter", "chars", "bytes", "lines", "split", "split_whitespace", "rev", "zip", "enumerate", "filter", "filter_map", "flat_map", "flatten", "take_while", "skip", "skip_while", "chain",
    "sum", "product", "count", "fold", "all", "any", "position", "collect", "first", "last", "get", "contains", "contains_key", "starts_with", "ends_with", "find", "trim", "to_lowercase",
    "to_uppercase", "to_ascii_lowercase", "to_ascii_uppercase", "eq_ignore_ascii_case", "is_ascii_digit", "from", "discriminant", "default", "keys", "values", "wrapping_sub",
];

#[derive(Default)]
pub struct Loud {
    known: HashMap<String, bool>, // the program's own functions, and whether one of that name is loud
}

impl Loud {
    pub fn new(bodies: &[(&str, Vec<&Expr>)]) -> Loud {
        let mut all = Loud { known: bodies.iter().map(|(n, _)| (n.to_string(), false)).collect() };
        loop {
            let found: Vec<String> = bodies.iter().filter(|(n, b)| !all.known[*n] && all.hears_in(b)).map(|(n, _)| n.to_string()).collect();
            if found.is_empty() {
                return all;
            }
            for n in found {
                all.known.insert(n, true);
            }
        }
    }

    fn is_loud(&self, name: &str) -> bool {
        self.known.get(name).copied().unwrap_or(false)
    }

    fn method(&self, name: &str) -> bool {
        // Both the program and std may have one, and which is meant is not known here.
        let std = !QUIET.contains(&name) && !self.known.contains_key(name);
        let shares = ["set", "replace", "take", "swap", "with", "store", "lock", "write", "borrow_mut", "update", "send", "next"].contains(&name);
        std || shares || self.is_loud(name) || name == "clone" && self.is_loud("drop") || name == "to_string" && self.is_loud("fmt")
    }

    // Something that `map` or `inspect` gets. What a closure changes is not its own.
    pub fn is_heard(&self, f: &Expr) -> bool {
        match &f.kind {
            ExprKind::Closure(_, body, _) => {
                let mut changes = false;
                walk(body, &mut |x| changes = changes || matches!(&x.kind, ExprKind::Assign(_, _, _)));
                changes || self.hears(&Block { stmts: Vec::new(), tail: Some(body.clone()) })
            }
            ExprKind::Path(p) => self.is_loud(&p.segs[p.segs.len() - 1]),
            _ => true,
        }
    }

    pub fn hears(&self, b: &Block) -> bool {
        self.hears_in(&inside(b))
    }

    pub fn hears_in(&self, all: &[&Expr]) -> bool {
        self.is_loud("deref") || all.iter().any(|x| {
            match &x.kind {
                ExprKind::Path(_) | ExprKind::Field(_, _) | ExprKind::Str(_) | ExprKind::Ref(_, _) => false, // most of them
                ExprKind::Assign(_, to, _) => !matches!(&to.kind, ExprKind::Path(p) if p.segs.len() == 1 && !p.segs[0].starts_with(|c: char| c.is_uppercase())),
                ExprKind::Macro(name, _) => !["matches", "format", "vec"].contains(&name.as_str()),
                ExprKind::Format(_) => self.is_loud("fmt"),
                ExprKind::Method(_, m, _, _) => self.method(m),
                ExprKind::Call(f, _) => match &f.kind {
                    ExprKind::Path(p) => {
                        let last = p.segs[p.segs.len() - 1].as_str();
                        let makes = last.starts_with(|c: char| c.is_uppercase());
                        makes && self.is_loud("drop") && !["Some", "Ok", "Err"].contains(&last) || !makes && (self.method(last) || p.segs.len() == 1 && !self.known.contains_key(last))
                    }
                    _ => true,
                },
                ExprKind::Binary(op, _, _) => match op.as_str() {
                    "==" | "!=" => self.is_loud("eq") || self.is_loud("ne"),
                    "<" | ">" | "<=" | ">=" => ["partial_cmp", "cmp", "lt", "gt", "le", "ge"].iter().any(|n| self.is_loud(n)),
                    _ => ["add", "sub", "mul", "div", "rem", "bitand", "bitor", "bitxor", "shl", "shr"].iter().any(|n| self.is_loud(n)),
                },
                ExprKind::Unary(_, _) => self.is_loud("neg") || self.is_loud("not"),
                ExprKind::Index(_, _) => self.is_loud("index"),
                ExprKind::For(_, _, _, _) => self.is_loud("next") || self.is_loud("into_iter"),
                ExprKind::Await(_) => true,
                _ => false,
            }
        })
    }
}
