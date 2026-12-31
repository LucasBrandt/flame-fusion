"""Trait objects of several types behind `&mut Box<dyn Tr>`: written over, swapped, replaced, taken and changed, in all that can hold
one, by way of parameters, returns, patterns, iterators, closures, generics and guards.

Everything hangs off `h: &mut H`, as in places.py. What is there afterwards says which type it is of.
"""
import random

HEAD = '''#![allow(warnings)]
use std::{mem, rc::Rc, cell::*, fmt::Debug, collections::*, ops::{Deref, DerefMut, Index, IndexMut}, panic::{self, AssertUnwindSafe}};
trait Tr: Debug { fn n(&self) -> i32; fn up(&mut self) -> i32; fn dup(&self) -> S; fn into(self: Box<Self>) -> S; fn by(&mut self, x: &mut S) { let k = self.up(); *x = mk(k + x.n()); } }
type S = Box<dyn Tr>;
#[derive(Debug, Clone)] struct A(i32); #[derive(Debug, Clone)] struct B { x: i32, s: String, l: Vec<i32> } #[derive(Debug, Clone)] enum E { N, I(i32), P { a: i32, b: String } } #[derive(Debug)] struct W { w: S, k: u8 } #[derive(Debug, Clone)] struct U;
impl Tr for A { fn n(&self) -> i32 { self.0 } fn up(&mut self) -> i32 { self.0 += 1; self.0 } fn dup(&self) -> S { Box::new(self.clone()) } fn into(self: Box<Self>) -> S { Box::new(E::I(self.0)) } }
impl Tr for B { fn n(&self) -> i32 { self.x + self.l.len() as i32 } fn up(&mut self) -> i32 { self.s.push('+'); self.l.push(self.x); self.x } fn dup(&self) -> S { Box::new(self.clone()) } fn into(self: Box<Self>) -> S { let k = self.n(); Box::new(W { w: self, k: k as u8 }) } }
impl Tr for E { fn n(&self) -> i32 { match self { E::N => 0, E::I(n) => *n, E::P { a, .. } => *a } } fn up(&mut self) -> i32 { *self = match self { E::N => E::I(1), E::I(n) => E::P { a: *n, b: "p".into() }, E::P { a, b } if *a > 5 => E::N, E::P { a, b } => { b.push('q'); *a += 2; E::P { a: *a, b: mem::take(b) } } }; self.n() } fn dup(&self) -> S { Box::new(self.clone()) } fn into(self: Box<Self>) -> S { self } }
impl Tr for W { fn n(&self) -> i32 { self.w.n() + 100 } fn up(&mut self) -> i32 { self.k += 1; let r = &mut self.w; if self.k % 2 == 0 { *r = mk(r.n() + 1); } r.up() } fn dup(&self) -> S { Box::new(W { w: self.w.dup(), k: self.k }) } fn into(self: Box<Self>) -> S { self.w } }
impl Tr for U { fn n(&self) -> i32 { -1 } fn up(&mut self) -> i32 { -2 } fn dup(&self) -> S { Box::new(U) } fn into(self: Box<Self>) -> S { Box::new(7) } }
impl Tr for i32 { fn n(&self) -> i32 { *self } fn up(&mut self) -> i32 { *self += 10; *self } fn dup(&self) -> S { Box::new(*self) } fn into(self: Box<Self>) -> S { Box::new(A(*self)) } }
impl Tr for String { fn n(&self) -> i32 { self.len() as i32 } fn up(&mut self) -> i32 { self.push('é'); self.n() } fn dup(&self) -> S { Box::new(self.clone()) } fn into(self: Box<Self>) -> S { Box::new(U) } }
impl Clone for S { fn clone(&self) -> S { self.dup() } } impl Default for S { fn default() -> S { Box::new(E::N) } }
#[derive(Debug, Clone)] enum K { N, One(S), Two { x: S, y: i32, z: S } } #[derive(Debug, Clone)] struct G<T> { t: T, n: i32 } #[derive(Debug, Clone)] struct L(Vec<S>);
impl<T> Deref for G<T> { type Target = T; fn deref(&self) -> &T { &self.t } } impl<T> DerefMut for G<T> { fn deref_mut(&mut self) -> &mut T { self.n += 1; &mut self.t } }
impl<T> G<T> { fn g(&mut self) -> &mut T { &mut self.t } fn set(&mut self, t: T) -> T { mem::replace(&mut self.t, t) } fn with<R>(&mut self, f: impl FnOnce(&mut T) -> R) -> R { f(&mut self.t) } }
impl Index<usize> for L { type Output = S; fn index(&self, i: usize) -> &S { &self.0[i] } } impl IndexMut<usize> for L { fn index_mut(&mut self, i: usize) -> &mut S { print!("l{i};"); &mut self.0[i] } }
impl K { fn k(&mut self) -> Option<&mut S> { match self { K::N => None, K::One(x) => Some(x), K::Two { x, y, z } => if *y > 0 { *y -= 1; Some(x) } else { Some(z) } } } }
#[derive(Debug, Clone)] struct H { d: S, v: Vec<S>, a: [S; 2], o: Option<S>, t: (S, i32), vv: Vec<Vec<S>>, m: BTreeMap<i32, S>, hm: HashMap<i32, S>, q: VecDeque<S>, k: K, bb: Box<S>, g: G<S>, c: RefCell<S>, rc: Rc<RefCell<S>>, r: Result<S, S>, w: Vec<(i32, S)>, l: L, ob: Option<Box<S>>, n: i32 }
impl H { fn dm(&mut self) -> &mut S { &mut self.d } fn at(&mut self, i: usize) -> Option<&mut S> { self.v.get_mut(i) } fn all(&mut self) -> Vec<&mut S> { let mut l: Vec<&mut S> = self.v.iter_mut().collect(); l.push(&mut self.d); l.extend(self.a.iter_mut()); l.extend(self.o.as_mut()); l } fn each(&mut self, f: &mut dyn FnMut(&mut S)) { f(&mut self.d); for x in self.v.iter_mut().chain(&mut self.a) { f(x); } if let Some(x) = &mut self.o { f(x) } } fn ob(&mut self) -> &mut dyn Tr { &mut *self.d } }
fn mk(n: i32) -> S { match n.rem_euclid(7) { 0 => Box::new(A(n)), 1 => Box::new(B { x: n, s: format!("s{n}"), l: vec![n] }), 2 => Box::new(E::I(n)), 3 => Box::new(n), 4 => Box::new(U), 5 => Box::new(W { w: mk(n / 7), k: 1 }), _ => Box::new("t".repeat(n.rem_euclid(9) as usize)) } }
fn set(x: &mut S, n: i32) { *x = mk(n); } fn up(x: &mut dyn Tr) -> i32 { x.up() } fn upb(x: &mut S) -> i32 { let k = x.up(); *x = mk(k); x.up() + up(&mut **x) }
fn same<T>(x: &mut T) -> &mut T { x } fn put<T>(x: &mut T, y: T) -> T { mem::replace(x, y) } fn sw<T>(x: &mut T, y: &mut T) { mem::swap(x, y) } fn take<T: Default>(x: &mut T) -> T { mem::take(x) } fn over<T: Clone>(x: &mut T, y: &T) { *x = y.clone(); }
fn pick<'a>(c: bool, x: &'a mut S, y: &'a mut S) -> &'a mut S { if c { x } else { y } } fn rec(x: &mut S, n: i32) { if n > 0 { *x = mk(x.n() + n); rec(x, n - 1); x.up(); } } fn tr(x: &mut S, n: i32) -> Result<&mut S, i32> { if x.n() % 3 == n { Err(x.n()) } else { *x = mk(n); Ok(x) } }
fn new(n: i32) -> H { H { d: mk(n), v: vec![mk(n + 1), mk(n + 2), mk(n + 3)], a: [mk(n + 4), mk(n + 5)], o: Some(mk(n + 6)), t: (mk(n + 7), 1), vv: vec![vec![mk(n + 8), mk(n + 2)], vec![], vec![mk(n + 3)]], m: [(1, mk(n + 4)), (2, mk(n + 5))].into(), hm: [(1, mk(n + 6))].into(), q: [mk(n), mk(n + 1), mk(n + 2)].into(), k: K::Two { x: mk(n + 3), y: 1, z: mk(n + 4) }, bb: Box::new(mk(n + 5)), g: G { t: mk(n + 6), n: 0 }, c: RefCell::new(mk(n + 1)), rc: Rc::new(RefCell::new(mk(n + 2))), r: if n % 2 == 0 { Ok(mk(n)) } else { Err(mk(n + 1)) }, w: vec![(1, mk(n + 2)), (2, mk(n + 3))], l: L(vec![mk(n + 4), mk(n + 5)]), ob: Some(Box::new(mk(n + 6))), n } }
'''


class Objects:
    def __init__(s, seed):
        s.r = random.Random(seed)
        s.n = 0
        s.drops = s.r.random() < .3

    def c(s, *a): return s.r.choice(a)
    def nm(s): s.n += 1; return f"x{s.n}"
    def ix(s, most=3): return s.r.randrange(most) if s.r.random() < .92 else s.r.randrange(most + 2)
    def num(s): return s.c(str(s.r.randrange(60)), str(s.r.randrange(60)), "h.n")

    # A place with a Box in it
    def pl(s):
        i = s.ix
        return s.c("h.d", "h.d", f"h.v[{i()}]", f"h.v[{i()}]", f"h.a[{i(2)}]", "h.t.0", f"h.vv[0][{i(2)}]", f"h.q[{i()}]", "h.g.t", f"h.w[{i(2)}].1", f"h.l[{i(2)}]", f"h.l.0[{i(2)}]", "*h.bb", "*h.g") if s.r.random() < .6 else "*" + s.ref()

    # A `&mut S`
    def ref(s, d=2):
        i, k = s.ix, s.r.randrange(38)
        if d > 0 and k < 8:
            x = s.mr(d - 1)
            return [f"same({x})", f"(&mut *{par(x)})", f"pick({s.c('true', 'false')}, &mut h.d, &mut h.v[{i()}])", f"tr({x}, 1).unwrap()", f"same::<S>({x})", f"{par(x)}.borrow_mut_()", f"{{ let y = {x}; y.up(); y }}", f"(if h.n % 2 == 0 {{ &mut h.d }} else {{ &mut h.t.0 }})"][k]
        return s.c("h.dm()", f"h.at({i()}).unwrap()", f"h.v.get_mut({i()}).unwrap()", f"h.v.{s.c('first', 'last')}_mut().unwrap()", f"h.v.iter_mut().nth({i()}).unwrap()", f"h.v.iter_mut().rev().nth({i()}).unwrap()", f"h.v.iter_mut().max_by_key(|x| x.n()).unwrap()", "h.o.as_mut().unwrap()", f"h.o.get_or_insert_with(|| mk({s.num()}))", f"h.o.insert(mk({s.r.randrange(9)}))", f"h.m.get_mut(&{i(2) + 1}).unwrap()", f"h.m.entry({i(4)}).or_insert_with(|| mk(3))", f"h.m.entry({i(4)}).or_default()", f"h.hm.entry(1).or_insert(mk(4))", "h.m.values_mut().next().unwrap()", "h.m.iter_mut().last().unwrap().1", f"h.q.{s.c('front', 'back')}_mut().unwrap()",
                   f"h.q.iter_mut().nth({i()}).unwrap()", "h.k.k().unwrap()", "h.g.g()", "h.bb.as_mut()", "h.c.get_mut()", f"h.w.iter_mut().map(|(_, x)| x).nth({i(2)}).unwrap()", f"h.all().remove({i(4)})", f"h.vv.iter_mut().flatten().nth({i()}).unwrap()", f"h.v.split_at_mut(1).1.last_mut().unwrap()", f"h.v.chunks_mut(2).nth({i(2)}).unwrap().last_mut().unwrap()", f"h.v.iter_mut().find(|x| x.n() > {i(9)}).unwrap()", "h.ob.as_deref_mut().unwrap()", f"&mut h.v[1..][{i(2)}]")

    def mr(s, d=2): return s.ref(d) if s.r.random() < .5 else "&mut " + s.place()
    def place(s): x = s.pl(); return x if not x.startswith("*h.") else f"*{x[1:]}"

    def val(s):
        return s.c(f"mk({s.num()})", f"mk({s.num()})", f"mk({s.num()})", f"{par(s.place())}.dup()", f"{par(s.place())}.clone()", f"mem::replace({s.mr()}, mk({s.num()}))", f"take({s.mr()})", "Box::new(A(5))", "Box::new(E::N) as S", "Box::new(B { x: 1, s: String::new(), l: vec![] })", f"Box::new(W {{ w: mk({s.num()}), k: 0 }})")

    def show(s, x): return f'print!("{{:?}} ", {x});'

    # What can be done with a `x: &mut S` in hand
    def use(s, x):
        k = s.num()
        return s.c(f"*{x} = {s.val2()};", f"*{x} = {s.val2()};", f"*{x} = mk({x}.n() + 1);", f"{x}.up();", f"set({x}, {s.r.randrange(30)});", s.show(f"put({x}, mk(8))"), s.show(f"mem::take({x})"), s.show(f"upb({x})"), s.show(f"up({x}.as_mut())"), s.show(f"up(&mut **{x})"), f"rec({x}, 3);", f"let mut y = mk(9); mem::swap({x}, &mut y); y.up(); {s.show('y')}", f"let y = {x}.clone(); *{x} = Box::new(W {{ w: y, k: 3 }});", f"{{ let y = &mut *{x}; *y = mk(4); y.up(); }}", f"let y = mem::replace({x}, Box::new(U)); *{x} = y.into();", f"let mut z = mk(3); {x}.by(&mut z); *{x} = z;", f"{x}.clone_from(&mk({s.r.randrange(30)}));", f"over({x}, &mk(6));", f"{{ let y = &mut *{x}; let z = &mut *y; *z = mk(11); }}", f"let mut f = |k| *{x} = mk(k); f(1); f(9);",
                   f"{{ let mut y = &mut *{x}; let yy = &mut y; **yy = mk(12); yy.up(); }}", f"let o: &mut dyn Tr = &mut **{x}; o.up();", f"let o: &mut dyn Tr = {x}.as_mut(); up(o);", f"while {x}.n() % 4 != 0 {{ *{x} = mk({x}.n() + 1); if {x}.n() < 0 {{ break; }} }}", f"let k = {x}.n(); {x}.by(&mut mk(k)); *{x} = Box::new(k);")

    def val2(s): return s.c(f"mk({s.r.randrange(60)})", "Box::new(A(5))", "Box::new(E::I(3))", "Box::new(8)", 'Box::new("ab".to_string())', "Default::default()")

    def st(s):
        i, k = s.ix, s.r.randrange(40)
        if k < 6: return f"{s.place()} = {s.val2()};"
        if k < 16:
            x = s.nm()
            return f"{{ let {x}: &mut S = {s.mr()}; {' '.join(s.use(x) for _ in range(s.r.randrange(1, 4)))} {s.show(x)} }}"
        if k < 18: return s.show(f"{par(s.place())}.up()")
        lists = s.c("h.v.iter_mut()", "&mut h.v", "&mut h.a", "h.q.iter_mut()", "h.m.values_mut()", "h.hm.values_mut()", "h.all()", "h.vv.iter_mut().flatten()", "h.w.iter_mut().map(|x| &mut x.1)", "h.o.iter_mut()", "h.v[1..].iter_mut().rev()", "h.v.iter_mut().chain(h.a.iter_mut())", "h.v.iter_mut().filter(|x| x.n() % 2 == 0)", "h.v.iter_mut().skip(1)", "h.l.0.iter_mut()")
        return [
            f"for x in {lists} {{ {s.use('x')} }}",
            f"for x in {lists} {{ {s.use('x')} {s.use('x')} }}",
            f"{{ let mut n = 0; for x in {lists} {{ n += 1; {s.use('x')} }} h.n += n; }}",
            f"for (i, (k, x)) in h.{s.c('m.iter_mut()', 'w.iter_mut().map(|(a, b)| (&*a, b))')}.enumerate() {{ if i % 2 == {i(2)} {{ {s.use('x')} }} }}",
            f"mem::swap(&mut h.d, {s.c('&mut h.t.0', f'&mut h.v[{i()}]', 'h.o.as_mut().unwrap()', '&mut h.g.t', '&mut *h.bb', 'h.k.k().unwrap()', 'h.c.get_mut()', '&mut *h.c.borrow_mut()', '&mut *h.rc.borrow_mut()')});",
            f"sw({s.c('&mut h.t.0', f'&mut h.v[{i()}]', 'h.o.as_mut().unwrap()', 'h.m.get_mut(&1).unwrap()')}, {s.c('&mut h.d', '&mut h.a[1]', '&mut h.g', 'h.k.k().unwrap()', '&mut *h.rc.borrow_mut()')});",
            f"h.{s.c('v', 'a', 'q', 'vv[0]')}.swap(0, 1);",
            f"{{ let (l, r) = h.v.split_at_mut({i()}); mem::swap(&mut l[0], &mut r[{i(2)}]); {s.use('(&mut l[0])')} }}",
            f"if let {s.c('[a, .., b]', '[a, b, ..]', '[a, _, b]')} = &mut h.v[..] {{ mem::swap(a, b); {s.use(s.c('a', 'b'))} }}",
            f"if let Some(x) = {s.c('&mut h.o', 'h.o.as_mut()', 'h.k.k()', 'h.at(1)', 'h.v.last_mut()', 'h.m.get_mut(&2)', 'h.ob.as_deref_mut()')} {{ {s.use('x')} {s.use('x')} }}",
            f"match &mut h.k {{ K::N => h.k = K::One(mk(3)), K::One(x) => {{ {s.use('x')} }} K::Two {{ x, y, z }} => {{ *y += 1; mem::swap(x, z); {s.use('x')} }} }}",
            f"match h.r {{ Ok(ref mut x) => {{ {s.use('x')} }} Err(ref mut x) => {{ {s.use('x')} }} }}",
            f"if let Ok(x) | Err(x) = &mut h.r {{ {s.use('x')} }}",
            f"{{ let H {{ d, t: (a, n), v, .. }} = &mut *h; *n += 1; mem::swap(d, a); {s.use('d')} v.push(mk(*n)); }}",
            f"{{ let {s.c('mut g = h.c.borrow_mut()', 'mut g = h.rc.borrow_mut()')}; *g = {s.val2()}; g.up(); {{ let x: &mut S = &mut g; {s.use('x')} }} {s.show('g')} }}",
            f"{{ let c = h.rc.clone(); *c.borrow_mut() = {s.val2()}; let mut x = RefMut::map(h.rc.borrow_mut(), |x| x); x.up(); *x = mk(2); }}",
            f"h.g.with(|x| {{ {s.use('x')} }}); {s.show('h.g.set(mk(2))')}",
            f"h.each(&mut |x| {{ {s.use('x')} }});",
            f"{{ let mut x = {s.val()}; {{ let x = &mut x; {s.use('x')} }} {s.show('x')} h.{s.c('v.push(x)', 'd = x', 'o = Some(x)', 'q.push_front(x)', 'a[0] = x', 'k = K::One(x)')}; }}",
            f"{{ let mut f = |x: &mut S| {{ {s.use('x')} x.n() }}; {s.show(f'f(&mut h.d) + f(&mut h.v[{i()}])')} }}",
            f"h.v.{s.c('retain_mut(|x| { *x = mk(x.n() + 1); x.n() % 3 != 0 })', 'sort_by_key(|x| x.n())', 'dedup_by_key(|x| { *x = mk(x.n()); x.n() })', 'reverse()', 'rotate_left(1)', 'fill(mk(4))', 'extend_from_within(..1)', 'resize(4, mk(5))', 'iter_mut().for_each(|x| *x = mk(x.n() + 2))', 'insert(1, mk(6))', 'truncate(2)')};",
            s.show(s.c("h.o.take()", "h.o.replace(mk(1))", "h.v.pop()", "h.v.swap_remove(0)", "h.c.replace(mk(3))", "h.c.take()", "h.m.insert(1, mk(9))", "h.o.as_mut().map(|x| put(x, mk(4)))", "h.o.as_mut().map(upb)", "h.o.as_deref_mut().map(up)", "h.v.iter_mut().map(|x| { *x = mk(x.n()); x.up() }).sum::<i32>()", "h.v.iter_mut().map(upb).collect::<Vec<_>>()", "h.o.take_if(|x| { *x = mk(3); x.n() > 2 })", "mem::take(&mut h.v)", "h.o.clone()", "h.m.entry(1).and_modify(|x| *x = mk(9)).or_default()", "mem::replace(&mut h.o, None)")),
        ][k - 18]

    def prog(s):
        out = [HEAD]
        if s.drops:
            for t, x in ("A", "self.0"), ("B", "self.x"), ("U", "0"): out.append(f"impl Drop for {t} {{ fn drop(&mut self) {{ print!(\"~{t}{{}};\", {x}); }} }}\n")
        n = 24
        for i in range(n): out.append(f"fn f{i}(h: &mut H) {{ {' '.join(s.st() for _ in range(s.r.randrange(1, 4)))} }}\n")
        out.append('''fn main() {
  panic::set_hook(Box::new(|i| { let m = i.payload(); print!("P {:?} {}:{} ", m.downcast_ref::<String>().cloned().or(m.downcast_ref::<&str>().map(|s| s.to_string())), i.location().unwrap().line(), i.location().unwrap().column()); }));
''')
        for i in range(n):
            out.append(f'  {{ let mut h = new({i}); print!("f{i}: "); let r = panic::catch_unwind(AssertUnwindSafe(|| f{i}(&mut h))); println!("{{}} {{h:?}}", r.is_ok()); }}\n')
        return "".join(out).replace(".borrow_mut_()", "").replace("&mut *&mut ", "&mut ") + "}\n"


def par(x): return x if x.startswith(("same(", "h.")) and not x.startswith("*") else f"({x})"
