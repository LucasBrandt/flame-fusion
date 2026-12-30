"""Operators on references: `&a + b`, `x -= &y`, `-&n`, `&&a < &&b`, sets and text, impls of the program's for each way of lending both sides, and
generic functions that ask for them (`for<'a> &'a T: Add<&'a T>`). Every one of its own impls says which it is, and what is dropped does.
"""
import random

OPS = {"add": "+", "sub": "-", "mul": "*", "div": "/", "rem": "%", "bitand": "&", "bitor": "|", "bitxor": "^", "shl": "<<", "shr": ">>"}


def impls():
    out = []
    for name, op in OPS.items():
        tr = {"bitand": "BitAnd", "bitor": "BitOr", "bitxor": "BitXor"}.get(name, name.title())
        for l, r, says in (("M", "M", "vv"), ("&M", "M", "rv"), ("M", "&M", "vr"), ("&M", "&M", "rr"), ("M", "i32", "vi"), ("i32", "M", "iv"), ("&M", "&i32", "rj")):
            x, y = ("self" if l == "i32" else "self.0"), ("o" if r == "i32" else "*o" if r == "&i32" else "o.0")
            out.append(f"impl {tr}<{r}> for {l} {{ type Output = M; fn {name}(self, o: {r}) -> M {{ print!(\"{name}{says} \"); M({x}.wrapping_{name}({y}{' as u32' if name[:2] == 'sh' else ''})) }} }}" if name not in ("bitand", "bitor", "bitxor") else
                f"impl {tr}<{r}> for {l} {{ type Output = M; fn {name}(self, o: {r}) -> M {{ print!(\"{name}{says} \"); M({x} {op} {y}) }} }}")
        out.append(f"impl {tr}Assign for M {{ fn {name}_assign(&mut self, o: M) {{ print!(\"{name}=v \"); self.0 = self.0.wrapping_{name}(o.0{' as u32' if name[:2] == 'sh' else ''}); }} }} impl {tr}Assign<&M> for M {{ fn {name}_assign(&mut self, o: &M) {{ print!(\"{name}=r \"); self.0 = self.0.wrapping_{name}(o.0{' as u32' if name[:2] == 'sh' else ''}); }} }}" if name[:3] != "bit" else
            f"impl {tr}Assign<&M> for M {{ fn {name}_assign(&mut self, o: &M) {{ print!(\"{name}=r \"); self.0 {op}= o.0; }} }}")
        if name in ("add", "sub", "mul"): # a list of numbers that cannot be copied, and says when it goes
            out.append(f"impl<'a> {tr}<&'a V> for &'a V {{ type Output = V; fn {name}(self, o: &V) -> V {{ V(self.0.iter().zip(&o.0).map(|(a, b)| a.wrapping_{name}(*b)).collect()) }} }} impl {tr}<V> for V {{ type Output = V; fn {name}(self, o: V) -> V {{ &self {op} &o }} }} impl {tr}<&V> for V {{ type Output = V; fn {name}(mut self, o: &V) -> V {{ self {op}= o; self }} }} impl {tr}<i32> for &V {{ type Output = V; fn {name}(self, o: i32) -> V {{ V(self.0.iter().map(|a| a.wrapping_{name}(o)).collect()) }} }} impl {tr}Assign<&V> for V {{ fn {name}_assign(&mut self, o: &V) {{ for (a, b) in self.0.iter_mut().zip(&o.0) {{ *a = a.wrapping_{name}(*b); }} }} }}")
    return "\n".join(out)


HEAD = '''#![allow(warnings)]
use std::{cell::*, collections::*, num::Wrapping, ops::*, panic, rc::Rc, time::Duration};
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord)] struct M(i32);
#[derive(Debug, Clone, PartialEq, PartialOrd)] struct V(Vec<i32>); impl Drop for V { fn drop(&mut self) { print!("~{:?} ", self.0); } }
impl Neg for M { type Output = M; fn neg(self) -> M { print!("negv "); M(-self.0) } } impl Neg for &M { type Output = M; fn neg(self) -> M { print!("negr "); M(-self.0) } } impl Not for &M { type Output = bool; fn not(self) -> bool { print!("notr "); self.0 == 0 } } impl Neg for &V { type Output = V; fn neg(self) -> V { V(self.0.iter().map(|x| -x).collect()) } }
impl PartialEq<i32> for M { fn eq(&self, o: &i32) -> bool { print!("eqi "); self.0 == *o } } impl PartialEq<M> for i32 { fn eq(&self, o: &M) -> bool { print!("ieq "); *self == o.0 } } impl PartialOrd<i32> for M { fn partial_cmp(&self, o: &i32) -> Option<std::cmp::Ordering> { print!("cmpi "); self.0.partial_cmp(o) } }
impl std::iter::Sum for M { fn sum<I: Iterator<Item = M>>(i: I) -> M { i.fold(M(0), |a, b| a + b) } } impl<'a> std::iter::Sum<&'a M> for M { fn sum<I: Iterator<Item = &'a M>>(i: I) -> M { i.fold(M(0), |a, b| a + b) } }
fn sq<T>(x: &T) -> T where for<'a> &'a T: Mul<&'a T, Output = T> { x * x }
fn both<'a, T>(x: &'a T, y: &'a T) -> T where &'a T: Add<Output = T> + Sub<Output = T>, T: Mul<Output = T> { (x + y) * (x - y) }
fn acc<T: Clone + for<'a> AddAssign<&'a T>>(xs: &[T], mut z: T) -> T { for x in xs { z += x; } z }
fn op<A, B, R>(a: A, b: B, f: impl Fn(A, B) -> R) -> R { f(a, b) }
fn less<T: PartialOrd + ?Sized>(a: &T, b: &T) -> bool { a < b }
'''


class Refs:
    def __init__(s, seed):
        s.r = random.Random(seed)

    def c(s, *a): return s.r.choice(a)
    def yes(s, p): return s.r.random() < p

    # Something of type t, or of `&t`.
    def v(s, t, d=2):
        if d < 0: return {"i32": "a", "i64": "l", "u8": "u", "f64": "f", "M": "m", "V": "v.clone()", "String": "s.clone()", "Set": "h.clone()"}[t]
        if t in ("i32", "i64", "u8"):
            lead = {"i32": "a", "i64": "l", "u8": "u"}[t]
            k = s.r.randrange(14) if d > 0 else s.r.randrange(3)
            if k < 2: return s.c(lead, f"{s.r.randrange(1, 9)}{t}", f"*r{lead}", f"**rr{lead}", f"(*b{lead})")
            if k == 2: return f"*&{lead}"
            if k < 9: return f"({s.any(t, d - 1)} {s.c('+', '-', '*', '/', '%', '&', '|', '^')} {s.any(t, d - 1)})"
            if k == 9: return f"({s.any(t, d - 1)} {s.c('<<', '>>')} {s.any(s.c('u8', 'i32'), -1)})"
            if k == 10: return f"(!{s.any(t, d - 1)})" if t == "u8" else f"(-{s.any(t, d - 1)})"
            if k == 11: return f"[{s.v(t, -1)}, {s.v(t, -1)}].iter().{s.c('sum', 'product')}::<{t}>()"
            if k == 12: return f"{s.any(t, d - 1)}.{s.c('wrapping_add', 'max', 'min')}({s.v(t, d - 1)})"
            return f"op({s.ref(t, -1)}, {s.any(t, -1)}, {s.c('|x, y| x + y', '|x, y| x * y', '|x, y| x - y')})"
        if t == "f64":
            return s.c("f", "*rf", "2.5", f"({s.any('f64', d - 1)} {s.c('+', '-', '*', '/', '%')} {s.any('f64', d - 1)})" if d > 0 else "f", f"(-{s.any('f64', d - 1)})" if d > 0 else "**rrf")
        if t == "M":
            k = s.r.randrange(12) if d > 0 else 0
            if k < 2: return s.c("m", "*rm", f"M({s.r.randrange(9)})", "**rrm", "*bm")
            if k < 7: return f"({s.any('M', d - 1)} {s.c(*OPS.values())} {s.any('M', d - 1)})"
            if k == 7: return f"({s.any('M', d - 1).replace('&&', '&') if s.yes(.5) else 'm'} {s.c(*OPS.values())} a)" if s.yes(.5) else f"(a {s.c(*OPS.values())} {s.v('M', d - 1)})"
            if k == 8: return f"(-{s.any('M', d - 1)})"
            if k == 9: return s.c(f"sq({s.ref('M', d - 1)})", f"both({s.ref('M', -1)}, {s.ref('M', -1)})", f"acc(&[m, m], {s.v('M', -1)})")
            if k == 10: return f"[{s.v('M', -1)}, {s.v('M', -1)}].{s.c('iter()', 'iter().copied()', 'into_iter()')}.sum::<M>()"
            return f"({s.ref('M', -1)} {s.c('+', '*')} &{s.r.randrange(9)})"
        if t == "V":
            k = s.r.randrange(9) if d > 0 else s.r.randrange(2)
            if k < 2: return s.c("v.clone()", "rv.clone()", f"V(vec![{s.r.randrange(9)}, 2])")
            if k < 5: return f"({s.any('V', d - 1)} {s.c('+', '-', '*')} {s.any('V', d - 1)})"
            if k == 5: return f"({s.ref('V', d - 1)} {s.c('+', '-', '*')} {s.v('i32', 0)})"
            if k == 6: return f"(-{s.ref('V', d - 1)})"
            if k == 7: return s.c(f"sq({s.ref('V', d - 1)})", f"both({s.ref('V', -1)}, {s.ref('V', -1)})", f"acc(&[{s.v('V', -1)}], {s.v('V', -1)})")
            return f"{{ let mut z = {s.v('V', d - 1)}; z {s.c('+', '-', '*')}= {s.ref('V', d - 1)}; z }}"
        if t == "String":
            return s.c("s.clone()", '"x".to_string()', f"({s.v('String', d - 1)} + {s.ref('String', -1)})" if d > 0 else "s.clone()", f"({s.v('String', d - 1)} + {s.c('&s[1..]', '*rrs', 'rs', '&*s', chr(34) + 'é' + chr(34))})" if d > 0 else "String::new()")
        if t == "Set":
            return s.c("h.clone()", "BTreeSet::from([3, 4])", f"({s.ref('Set', d - 1)} {s.c('|', '&', '-', '^')} {s.ref('Set', d - 1)})" if d > 0 else "h.clone()", f"({s.ref('Set', -1)} {s.c('|', '&', '-', '^')} {s.ref('Set', -1)})")

    def ref(s, t, d=2):
        x = {"i32": "a", "i64": "l", "u8": "u", "f64": "f", "M": "m", "V": "v", "String": "s", "Set": "h"}[t]
        return s.c(f"r{x}", f"&{x}", f"*rr{x}", f"&{s.v(t, d)}", f"&*r{x}", f"r{x}")
    def any(s, t, d=2): return s.v(t, d) if s.yes(.45) else s.ref(t, d)

    def test(s):
        t = s.c("i32", "M", "f64", "V", "String", "Set", "u8", "i64")
        op = s.c("==", "!=", "<", ">=", ">", "<=")
        k = s.r.randrange(9)
        if k < 3: return f"{s.v(t, 1)} {op} {s.v(t, 1)}".replace("<", "<", 1) if t in ("V", "String", "Set") or True else ""
        if k < 5: return f"{s.ref(t, 1)} {op} {s.ref(t, 1)}"
        if k == 5: return f"&{s.ref(t, 1)} {op} &{s.ref(t, 1)}"
        if k == 6: return f"less({s.ref(t, 1)}, {s.ref(t, 1)})"
        if k == 7: return s.c(f"m {op} a", "a == m", "m == *ra", f"*rm {op} *ra", f"!{s.ref('M', 1)}", f"!!{s.ref('M', 1)}")
        return s.c('s == "ab"', '"ab" == s', '*rs == "ab"', 'rs == "ab"', '&s[..] == *rs', 's.as_str() == rs', '*rs == &s[..]', 'Some(&a) == Some(ra)', 'Some(ra) > None', '(ra, rs) == (&a, &s)', '[ra, rra][0] < &9', 'vec![rm] == [&m]', 'ba == bb', 'ba < bb', '*ba == a', 'Rc::new(a) == Rc::new(*ra)', '&v.0[..] == [1, 2]', '&v.0 == &[1, 2, 3]', '[1, 2, 3] == *v.0')

    def change(s):
        t = s.c("i32", "i32", "u8", "f64", "M", "M", "V", "String", "i64")
        x = {"i32": "a", "i64": "l", "u8": "u", "f64": "f", "M": "m", "V": "v", "String": "s"}[t]
        op = s.c("+", "-", "*") if t == "V" else "+" if t == "String" else s.c("+", "-", "*", "/", "%") if t == "f64" else s.c("+", "-", "*", "/", "%", "&", "|", "^")
        by = s.ref(t, 1) if t in ("V", "String") or s.yes(.6) else s.v(t, 1)
        how = s.c("z {o}= {b};", "{{ let q = &mut z; *q {o}= {b}; }}", "{{ let mut q = Box::new(z.clone()); *q {o}= {b}; z = *q; }}", "{{ let q = &mut &mut z; **q {o}= {b}; }}", "{{ let c = RefCell::new(z.clone()); *c.borrow_mut() {o}= {b}; z = c.into_inner(); }}", "for q in [&mut z] {{ *q {o}= {b}; }}", "{{ let mut q = vec![z.clone()]; q[0] {o}= {b}; q.iter_mut().for_each(|q| *q {o}= {b}); z = q.remove(0); }}")
        return f"{{ let mut z = {x}.clone(); {how.format(o=op, b=by)} z }}"

    def prog(s):
        lines = []
        for i in range(60):
            k = s.r.random()
            x = s.test() if k < .25 else s.change() if k < .45 else s.any(s.c("i32", "i32", "M", "M", "M", "V", "V", "String", "Set", "f64", "u8", "i64"), 3)
            if k > .97: x = s.c("Duration::from_millis(5) * 3 + Duration::ZERO", "(Wrapping(250u8) + Wrapping(9)) * &Wrapping(2)", "&Wrapping(1i32) - &Wrapping(i32::MIN)", "[1, 2].iter().zip(&[3, 4]).map(|(a, b)| a * b).sum::<i32>()", "[ra, &a].iter().map(|x| **x + 1).fold(0, |x, y| x - y)", "v.0.iter().map(|x| x * x - 1).rev().collect::<Vec<_>>()", "v.0.iter().filter(|x| *x % 2 == 1).count()", "v.0.iter().filter(|&&x| x & 1 == 1).max()== Some(&3)")
            lines.append(f'    println!("{i} {{:?}}", panic::catch_unwind(panic::AssertUnwindSafe(|| {{ {x} }})).ok());\n')
        a, l, u = s.c(3, 1, -7, 2147483647), s.c(5, -9, 1 << 40), s.c(0, 3, 200, 255)
        lead = f"    let (a, l, u, f, m, v, s, h) = ({a}i32, {l}i64, {u}u8, {s.c('1.5', '-0.0', '1e300')}f64, M({s.c(0, 4, -3)}), V(vec![1, 2, 3]), String::from({s.c('\"ab\"', '\"éa\"', '\"b\"') if False else s.r.choice(['\"ab\"', '\"abc\"', '\"ba\"'])}), BTreeSet::from([1, 2, 3]));\n"
        lead += "".join(f"    let r{x} = &{x}; let rr{x} = &r{x};\n" for x in "alufmvsh") + "    let (ba, bb, bl, bu, bm) = (Box::new(a), Box::new(2), Rc::new(l), Box::new(u), Box::new(m));\n    let rra = &ra;\n"
        return HEAD + impls() + "\nfn main() {\n    panic::set_hook(Box::new(|_| {}));\n" + lead + "".join(lines) + "}\n"
