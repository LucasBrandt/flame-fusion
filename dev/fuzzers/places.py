"""Mutable places: `&mut` into lists, slices, options, boxes, tuples and structs, several of them at once, handed about, swapped,
replaced, taken and written through; slices of lists and of text; and indexes that are out of range.

Everything hangs off `h: &mut H`. An expression of type `&mut T` is made by going down from there.
"""
import random

HEAD = '''#![allow(warnings)]
use std::{mem, collections::*, panic::{self, AssertUnwindSafe}};
#[derive(Debug, Clone, Default, PartialEq)] struct P { a: i32, s: String, l: Vec<i32>, t: (i32, u8) }
#[derive(Debug, Clone, PartialEq, Default)] enum E { #[default] N, I(i32), V(Vec<i32>), P { p: P, k: u8 }, B(Box<E>) }
#[derive(Debug, Clone, PartialEq, Default)] struct H { p: P, v: Vec<P>, g: Vec<Vec<i32>>, a: [i32; 4], q: [P; 2], o: Option<P>, oi: Option<i32>, b: Box<P>, bi: Box<i32>, e: E, es: Vec<E>, s: String, ss: Vec<String>, m: BTreeMap<i32, P>, mi: HashMap<i32, i32>, d: VecDeque<i32>, w: Vec<(i32, String)>, oo: Option<Box<P>>, n: i32, bs: Vec<u8>, u: u8 }
fn t(n: i32) -> i32 { print!("{n};"); n }
fn ix(n: i32) -> usize { print!("i{n};"); n as usize }
impl P { fn am(&mut self) -> &mut i32 { &mut self.a } fn lm(&mut self) -> &mut Vec<i32> { &mut self.l } fn me(&mut self) -> &mut P { self } fn two(&mut self) -> (&mut i32, &mut String) { (&mut self.a, &mut self.s) } fn bump(&mut self) -> i32 { self.a += 1; self.a } }
impl E { fn i(&mut self) -> Option<&mut i32> { match self { E::I(n) => Some(n), E::V(v) => v.last_mut(), E::P { p, .. } => Some(&mut p.a), E::B(b) => b.i(), E::N => None } } }
impl H { fn pm(&mut self, i: usize) -> &mut P { &mut self.v[i] } fn first(&mut self) -> Option<&mut P> { self.v.first_mut() } fn all(&mut self) -> impl Iterator<Item = &mut P> { self.v.iter_mut().chain(self.q.iter_mut()) } }
fn inc(x: &mut i32) -> i32 { *x += 1; *x }
fn same<T>(x: &mut T) -> &mut T { x }
fn put<T>(x: &mut T, y: T) -> T { mem::replace(x, y) }
fn pick<'a, T>(c: bool, x: &'a mut T, y: &'a mut T) -> &'a mut T { if c { x } else { y } }
fn mk(n: i32) -> P { P { a: n, s: format!("s{n}"), l: vec![n, n + 1], t: (n, 7) } }
fn new() -> H { H { p: mk(1), v: vec![mk(2), mk(3), mk(4)], g: vec![vec![1, 2, 3], vec![], vec![4]], a: [5, 6, 7, 8], q: [mk(9), mk(10)], o: Some(mk(11)), oi: Some(12), b: Box::new(mk(13)), bi: Box::new(14), e: E::P { p: mk(15), k: 1 }, es: vec![E::I(16), E::V(vec![17, 18]), E::B(Box::new(E::I(19))), E::N], s: "añb".into(), ss: vec!["x".into(), "yé".into()], m: [(1, mk(20)), (2, mk(21))].into(), mi: [(1, 22)].into(), d: [23, 24, 25].into(), w: vec![(26, "w".into()), (27, "z".into())], oo: Some(Box::new(mk(28))), n: 29, bs: vec![97, 98, 99], u: 250 } }
'''


class Places:
    def __init__(s, seed):
        s.r = random.Random(seed)
        s.n = 0

    def c(s, *a): return s.r.choice(a)
    def nm(s): s.n += 1; return f"x{s.n}"
    def ix(s, most=3): # mostly in range
        n = s.r.randrange(most) if s.r.random() < .85 else s.r.randrange(most + 3)
        return s.c(str(n), str(n), f"ix({n})")

    # A place, an lvalue, of type t. d: how much further to go
    def pl(s, t, d=3):
        if t == "i32":
            k = s.r.randrange(24)
            if d <= 0: return s.c("h.n", "h.p.a", "h.a[1]")
            if k < 4: return s.pl("P", d - 1) + "." + s.c("a", "t.0", "a")
            if k < 7: return f"{s.pl('L', d - 1)}[{s.ix(2)}]"
            return [f"h.a[{s.ix(4)}]", "*h.bi", "h.n", f"*h.oi.as_mut().unwrap()", f"*{s.pl('P', d - 1)}.am()", f"h.w[{s.ix(2)}].0", f"h.d[{s.ix()}]", f"*h.mi.entry(1).or_insert(5)", f"*{s.pl('L', d - 1)}.{s.c('last_mut', 'first_mut')}().unwrap()", f"*h.mi.get_mut(&1).unwrap()", f"*{s.pl('E', d - 1)}.i().unwrap()", f"*h.a.iter_mut().max().unwrap()", f"*{s.pl('L', d - 1)}.iter_mut().rev().nth({s.ix(2)}).unwrap()", f"*{s.mr('i32', d - 1)}", f"h.a[1..][{s.ix(3)}]", f"*{s.pl('P', d - 1)}.two().0", "h.n"][k - 7]
        if t == "P":
            if d <= 0: return s.c("h.p", "h.v[0]")
            k = s.r.randrange(17)
            return ["h.p", f"h.v[{s.ix()}]", f"h.q[{s.ix(2)}]", "h.o.as_mut().unwrap()", "(*h.b)", f"h.pm({s.ix()})", "h.first().unwrap()", f"h.m.get_mut(&{s.r.randrange(3)}).unwrap()", "(**h.oo.as_mut().unwrap())", f"{s.pl('P', d - 1)}.me()", f"h.all().nth({s.ix(5)}).unwrap()", f"h.v.iter_mut().find(|p| p.a > {s.ix(4)} as i32).unwrap()", f"h.m.entry({s.r.randrange(4)}).or_default()", f"h.v.last_mut().unwrap()", f"h.v[..2].split_first_mut().unwrap().0", "h.o.get_or_insert_with(|| mk(50))", f"h.q.each_mut()[{s.ix(2)}]"][k]
        if t == "L":
            if d <= 0: return s.c("h.g[0]", "h.p.l")
            return s.c(s.pl("P", d - 1) + ".l", f"h.g[{s.ix()}]", f"{s.pl('P', d - 1)}.lm()", f"h.g.last_mut().unwrap()", "h.p.l")
        if t == "S":
            return s.c(s.pl("P", d - 1) + ".s", f"h.ss[{s.ix(2)}]", "h.s", f"h.w[{s.ix(2)}].1")
        if t == "E":
            return s.c("h.e", f"h.es[{s.ix(4)}]", "h.es.last_mut().unwrap()", f"h.es[{s.ix(4)}]")
        if t == "u8": return s.c("h.u", f"h.bs[{s.ix(3)}]", s.pl("P", d - 1) + ".t.1")
        if t == "O": return "h.o"

    # `&mut T`
    def mr(s, t, d=2):
        x = s.pl(t, d)
        if x.startswith("*") and x != "*h.bi" and s.r.random() < .5: return x[1:]
        r = x if t == "P" and re_ref(x) else f"&mut {x}"
        if t == "L" and x.endswith((".lm()", ".unwrap()")): r = x
        if t == "E" and x.endswith(".unwrap()"): r = x
        k = s.r.randrange(8)
        if k == 0: return f"same({r})"
        if k == 1: return f"&mut *{par(r)}"
        return r

    def val(s, t, d=2):
        if t == "i32": return s.c(str(s.r.randrange(90)), f"t({s.r.randrange(90)})", s.pl("i32", d - 1), f"({s.pl('i32', d - 1)} + 1)")
        if t == "P": return s.c(f"mk({s.r.randrange(30, 99)})", s.pl("P", d - 1).replace(".me()", "") + ".clone()")
        if t == "L": return s.c(f"vec![{s.r.randrange(9)}, t(8), 7]", "vec![]", s.pl("L", d - 1) + ".clone()")
        if t == "S": return s.c('"né".to_string()', "String::new()", s.pl("S", d - 1) + ".clone()")
        if t == "E": return s.c("E::I(3)", "E::V(vec![1])", f"E::P {{ p: mk(60), k: 2 }}", "E::N", "E::B(Box::new(E::I(4)))", s.pl("E", d - 1) + ".clone()")
        if t == "u8": return s.c("3u8", "255u8", s.pl("u8", d - 1))

    def show(s, x): return f'print!("{{:?}} ", {x});'

    # What can be done with a `x: &mut T` in hand
    def use(s, x, t):
        if t == "i32": return s.c(f"*{x} += {s.c('1', 't(2)')};", f"inc({x});", f"{s.show(f'put({x}, 40)')}", f"*{x} = *{x} * 2;", f"let y = &mut *{x}; *y -= 1;", f"mem::swap({x}, &mut 77);", s.show(f"mem::take({x})"))
        if t == "u8": return s.c(f"*{x} = {x}.wrapping_add(9);", f"*{x} += 6;", s.show(f"mem::take({x})"))
        if t == "P": return s.c(f"{x}.a += 1;", f"{x}.l.push({x}.a);", s.show(f"put({x}, mk(41))"), f"let (a, b) = {x}.two(); *a += 1; b.push('!');", s.show(f"mem::take({x}).a"), f"let P {{ a, l, .. }} = {x}; *a += l.len() as i32; l.clear();", f"mem::swap(&mut {x}.a, &mut {x}.t.0);", f"*{x} = P {{ a: 5, ..{x}.clone() }};", f"*{x} = P {{ s: mem::take(&mut {x}.s), ..Default::default() }};", s.show(f"{x}.bump()"))
        if t == "L": return s.c(f"{x}.push(1);", f"{x}.swap(0, 1);", f"{x}.truncate(1);", f"for y in {x}.iter_mut() {{ *y += 1; }}", f"{x}.insert({s.ix()}, 6);", s.show(f"{x}.pop()"), s.show(f"{x}.remove({s.ix(2)})"), f"{x}.extend_from_within(..);", s.show(f"mem::take({x})"), f"let y = &mut {x}[1..]; y[0] = 9;", f"if let Some(y) = {x}.get_mut({s.ix()}) {{ *y = 8; }}", s.show(f"{x}.split_off(1)"), s.show(f"{x}.drain(..1).collect::<Vec<_>>()"), f"if let [a, .., b] = &mut {x}[..] {{ mem::swap(a, b); }}", f"let (a, b) = {x}.split_at_mut({s.ix(2)}); if let Some(y) = b.first_mut() {{ *y += a.len() as i32; }}", s.show(f"{x}.swap_remove(0)"), f"{x}.retain(|y| y % 2 == 0);", f"{x}.rotate_left(1);", f"{x}.reverse();", f"{x}.dedup();", f"{x}.resize(4, 0);")
        if t == "S": return s.c(f"{x}.push('é');", s.show(f"{x}.pop()"), s.show(f"{x}.remove({s.ix(2)})"), f"{x}.insert({s.ix()}, 'q');", s.show(f"&{x}[..{s.ix(4)}]"), s.show(f"&{x}[{s.ix()}..]"), s.show(f"{x}.get({s.ix()}..{s.ix(4)})"), f"{x}.truncate({s.ix()});", s.show(f"{x}.split_at({s.ix()})"), s.show(f"{x}.split_off({s.ix()})"), f"{x}[..1].make_ascii_uppercase();", f"{x}.replace_range(..1, \"zz\");", s.show(f"mem::take({x})"), s.show(f"{x}.char_indices().nth({s.ix()})"), f"{x}.retain(|c| c != 'a');", f"{x}.insert_str(1, \"mm\");")
        if t == "E": return s.c(f"if let E::I(n) = {x} {{ *n += 1; }}", f"match {x} {{ E::N => *{x} = E::I(1), E::I(n) => {{ let k = *n; *{x} = E::V(vec![k]); }} E::V(v) => v.push(3), E::P {{ p, k }} => {{ p.a += *k as i32; *k += 1; }} E::B(b) => **b = E::N }}", s.show(f"put({x}, E::N)"), f"if let Some(n) = {x}.i() {{ *n *= 2; }}", f"*{x} = E::B(Box::new(mem::take({x})));", f"while let E::B(b) = {x} {{ *{x} = mem::take(&mut **b); }}", f"if let E::P {{ p: P {{ a, .. }}, .. }} | E::B(box_p!(a)) = {x} {{ }}" if False else f"if let E::P {{ p, .. }} = {x} {{ mem::swap(&mut p.a, &mut p.t.0); }}")

    def st(s):
        k = s.r.randrange(44)
        t = s.c("i32", "i32", "i32", "P", "P", "L", "S", "E", "u8")
        T = {"P": "P", "L": "Vec<i32>", "S": "String", "E": "E"}.get(t, t)
        if k < 5: return f"{s.pl(t) if t != 'P' and t != 'E' and t != 'L' else '*' + par(s.mr(t))} = {s.val(t)};"
        if k < 8: return f"{s.pl('i32')} {s.c('+=', '-=', '*=')} {s.val('i32')};"
        if k < 16: x = s.nm(); return f"{{ let {x}: &mut {T} = {s.mr(t)}; {s.use(x, t)} }}"
        if k < 18: x = s.nm(); return f"{{ let {x}: &mut {T} = {s.mr(t)}; {s.use(x, t)} {s.use(x, t)} {s.show(x)} }}"
        if k == 18: a, b = s.r.sample(["h.p", "h.v[0]", "h.q[0]", "*h.b", "h.q[1]", "h.m.get_mut(&1).unwrap()"], 2); return f"mem::swap({'' if a.endswith(')') else '&mut '}{a}, {'' if b.endswith(')') else '&mut '}{b});" if ("q" not in a or "q" not in b) else "h.q.swap(0, 1);"
        if k == 19: return f"h.{s.c('v', 'g', 'a', 'es', 'ss', 'w', 'bs')}.swap({s.ix()}, {s.ix()});"
        if k == 20: i, j = s.ix(), s.ix(); return f"{{ let (l, r) = h.v.split_at_mut({s.ix()}); mem::swap(&mut l[{i}], &mut r[{s.ix(2)}]); l[0].a += r.len() as i32; }}"
        if k == 21: return f"{{ let (l, r) = h.a.split_at_mut({s.ix(4)}); r[0] += l.iter().sum::<i32>(); if let Some(x) = l.last_mut() {{ mem::swap(x, &mut r[{s.ix(2)}]); }} }}"
        if k == 22: return f"if let [a, b, rest @ ..] = &mut h.{s.c('v[..]', 'v.as_mut_slice()', 'q[..]')} {{ mem::swap(a, b); if let Some(x) = rest.first_mut() {{ x.a = a.a; }} }}"
        if k == 23: return f"if let Some(x) = &mut h.{s.c('o', 'oi', 'oo')} {{ {s.c('let y = x;', 'let _ = &x;')} }} {s.show('h.oi.take()')} h.oi = Some(1);"
        if k == 24: return s.show(s.c("h.o.take()", "h.oi.replace(3)", "h.oo.take().map(|b| *b)", "h.o.as_mut().map(|p| p.bump())", "h.oi.as_mut().map(inc)", "h.oi.insert(4)", "h.oo.as_deref_mut().map(P::bump)", "h.o.replace(mk(70)).map(|p| p.a)", "h.oi.get_or_insert(6)", "h.oi.take_if(|x| { *x += 1; *x > 3 })", "h.o.as_ref().map(|p| p.a).zip(h.oi)", "h.o.get_or_insert_with(|| mk(71)).bump()"))
        if k == 25: return f"for p in {s.c('h.v.iter_mut()', '&mut h.q', 'h.all()', 'h.m.values_mut()', 'h.v[1..].iter_mut().rev()', 'h.o.iter_mut()')} {{ {s.use('p', 'P')} }}"
        if k == 26: return f"for (i, x) in {s.c('h.a.iter_mut()', 'h.d.iter_mut()', 'h.g.iter_mut().flatten()', 'h.mi.values_mut()', 'h.a[1..3].iter_mut()')}.enumerate() {{ *x += i as i32; {s.c('inc(x);', '')} }}"
        if k == 27: return f"for c in h.{s.c('a', 'bs', 'v')}.{s.c('chunks_mut', 'chunks_exact_mut')}(2) {{ c.reverse(); }}"
        if k == 28: return f"{{ let a = &mut h.a; let b = &mut a[{s.ix()}..]; b[0] = 1; let c = &mut b[..{s.ix(2)}]; c.fill(2); a[0] += 1; }}"
        if k == 29: return f"{{ let x = pick({s.c('true', 'false')}, &mut h.p, &mut h.v[{s.ix()}]); {s.use('x', 'P')} }}"
        if k == 30: return f"{{ let x = if h.n % 2 == {s.c(0, 1)} {{ {s.mr('i32')} }} else {{ &mut h.n }}; {s.use('x', 'i32')} }}"
        if k == 31: return f"{{ let mut f = |d: i32| {{ {s.pl('i32')} += d; }}; f(1); f(t(2)); }}"
        if k == 32: return f"{{ let mut rs: Vec<&mut i32> = h.a.iter_mut().collect(); *rs[{s.ix(4)}] = 90; rs.swap(0, 2); *rs[0] += 1; let last = rs.pop().unwrap(); *last = 91; mem::swap(&mut *rs[0], last); }}"
        if k == 33: return f"{{ let mut o = Some(&mut h.p); if let Some(p) = o.as_mut() {{ p.a += 1; }} let p = o.take().unwrap(); {s.use('p', 'P')} }}"
        if k == 34: return f"({s.pl('i32')}, {s.c('h.n', '_', 'h.a[3]')}) = ({s.val('i32')}, {s.val('i32')});"
        if k == 35: return f"[h.a[0], h.n, ..] = [{s.val('i32')}, t(1), 2, 3];"
        if k == 36: return f"h.a.{s.c('copy_within(1.., 0)', 'rotate_right(1)', 'fill(3)', 'reverse()', 'sort_by(|x, y| y.cmp(x))', 'copy_from_slice(&[1, 2, 3, 4])', 'copy_within(..3, 2)', 'swap_with_slice(&mut [4, 3, 2, 1])')};"
        if k == 37: return s.show(s.c(f"&h.s[{s.ix(4)}..{s.ix(5)}]", f"h.s.get(..{s.ix(4)})", f"&h.a[{s.ix(4)}..{s.ix(5)}]", f"&h.a[..={s.ix(4)}]", f"h.g[{s.ix()}].get({s.ix()})", f"&h.g[{s.ix()}][{s.ix()}..]", f"h.ss[{s.ix(2)}].as_bytes()[{s.ix(3)}]", f"h.s.chars().nth({s.ix()}).unwrap()"))
        if k == 38: return f"{{ let H {{ p, v, n, .. }} = &mut *h; *n += p.a; v[{s.ix()}].a = *n; mem::swap(p, &mut v[{s.ix()}]); }}"
        if k == 39: return f"{{ let mut c = h.{s.c('p', 'v[0]', 'q[1]')}.clone(); c.a = 55; {{ let c = &mut c; {s.use('c', 'P')} }} {s.show('c')} }}"
        if k == 40: return f"h.d.{s.c('push_front(1)', 'swap(0, 2)', 'rotate_left(2)', 'make_contiguous().reverse()', 'truncate(2)', 'insert(1, 9)')};"
        if k == 41: return f"if let Some((a, b)) = h.w.get_mut({s.ix()}).map(|(a, b)| (a, b)) {{ *a += 1; {s.use('b', 'S')} }}"
        if k == 42: return f"{{ let mut cur = &mut h.es[{s.ix(4)}]; loop {{ match cur {{ E::B(b) => cur = b, E::I(n) => {{ *n += 100; break; }} o => {{ *o = E::I(0); break; }} }} }} }}"
        return s.show(s.c(f"{s.pl('P')}.bump()", f"inc({s.mr('i32')})", f"put({s.mr('i32')}, {s.r.randrange(9)})", f"mem::take({s.mr('S')})", f"mem::replace({s.mr('L')}, vec![1])"))

    def prog(s):
        out = [HEAD]
        n = 30
        for i in range(n): out.append(f"fn f{i}(h: &mut H) {{ {' '.join(s.st() for _ in range(s.r.randrange(1, 4)))} }}\n")
        out.append('''fn main() {
  panic::set_hook(Box::new(|i| { let m = i.payload(); print!("P {:?} {}:{} ", m.downcast_ref::<String>().cloned().or(m.downcast_ref::<&str>().map(|s| s.to_string())), i.location().unwrap().line(), i.location().unwrap().column()); }));
''')
        for i in range(n):
            out.append(f'  {{ let mut h = new(); print!("f{i} 0: "); let r = panic::catch_unwind(AssertUnwindSafe(|| f{i}(&mut h))); println!("{{}} {{h:?}}", r.is_ok()); }}\n')
        return "".join(out).replace("h.mi.values_mut()", "h.m.values_mut().map(|p| &mut p.a)") + "}\n"


def re_ref(x): return x.endswith((".unwrap()", ".me()", ".or_default()", ".0", "mk(50))")) or x.startswith("h.pm(") and x.endswith(")") or x.startswith("h.q.each_mut()")
def par(x): return x if x.startswith(("same(", "h.")) else f"({x})"
