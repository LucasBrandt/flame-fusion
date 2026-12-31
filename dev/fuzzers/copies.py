"""Clones that the program wrote, heard and seen (what they make differs from what they copy), in all that clones what it holds: lists,
maps, boxes, Rcs, Cows, ranges, cells, closures, iterators, structs and enums, one in the other, and by every way that std has to ask for
one. Each function runs again with a panic in its first clone, in its second and so on, and what is dropped then shows as well.
"""
import random

HEAD = '''#![allow(warnings)]
use std::{array, borrow::Cow, cell::*, cmp::Reverse, collections::*, fmt::Debug, iter, mem::{self, ManuallyDrop}, ops::{Bound, ControlFlow, Range, RangeInclusive}, panic::{self, AssertUnwindSafe}, pin::Pin, rc::Rc, sync::Arc, task::Poll};
thread_local! { static BOMB: Cell<i32> = Cell::new(0); }
fn tick(s: &str, n: i32) { print!("{s}{n} "); BOMB.with(|b| { let k = b.get(); b.set(k - 1); if k == 1 { panic!("boom") } }) }
#[derive(Debug, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)] struct C(i32); impl Clone for C { fn clone(&self) -> C { tick("C", self.0); C(self.0 + 50) } }
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)] struct V(i32);
impl Clone for V { fn clone(&self) -> V { tick("c", self.0); V(self.0 + 100) } }
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)] struct W { n: i32, s: String }
impl Clone for W { fn clone(&self) -> W { tick("w", self.n); W { n: self.n + 100, s: self.s.clone() + "'" } } fn clone_from(&mut self, o: &W) { tick("f", self.n * 1000 + o.n); self.n = o.n + 200; self.s.push('<'); } }
trait Tr: Debug { fn dup(&self) -> D; fn n(&self) -> i32; } type D = Box<dyn Tr>;
impl Tr for V { fn dup(&self) -> D { tick("d", self.0); Box::new(X(self.0 + 1)) } fn n(&self) -> i32 { self.0 } } #[derive(Debug)] struct X(i32); impl Tr for X { fn dup(&self) -> D { tick("x", self.0); Box::new(V(self.0 + 1)) } fn n(&self) -> i32 { self.0 } }
impl Clone for D { fn clone(&self) -> D { self.dup() } }
#[derive(Debug)] struct Z(i32); impl Clone for Box<Z> { fn clone(&self) -> Box<Z> { tick("z", self.0); Box::new(Z(self.0 + 7)) } }
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)] struct G<T> { t: T, k: i32 } #[derive(Debug, Clone)] struct P<T>(T, T); #[derive(Debug, Clone)] enum E<T> { N, A(T), B { x: T, y: T } }
#[derive(Debug)] struct O<T>(Vec<T>); impl<T: Clone> Clone for O<T> { fn clone(&self) -> O<T> { tick("o", self.0.len() as i32); O(self.0.iter().rev().cloned().collect()) } }
fn show<T: Debug>(x: T) { print!("{x:?} "); } fn dup<T: Clone>(x: &T) -> T { x.clone() } fn dup2<T: Clone>(x: T) -> (T, T) { (x.clone(), x) } fn from<T: Clone>(x: &mut T, y: &T) { x.clone_from(y) } fn own<T: ToOwned + ?Sized>(x: &T) -> T::Owned { x.to_owned() }
fn all<T: Clone>(x: &[T]) -> Vec<T> { x.to_vec() } fn many<T: Clone, I: Iterator<Item = T> + Clone>(x: &I) -> Vec<T> { x.clone().collect() } fn twice<T, F: Fn() -> T + Clone>(f: &F) -> (T, T) { let g = f.clone(); (g(), f()) }
fn by<T: Debug>(f: impl FnOnce() -> T + Clone) { let g = f.clone(); show(g()); show(f()); }
'''

# How a type is written; {} is for what it holds
OF = {
    "Vec<{}>": "vec![{}, {}]", "[{}; 2]": "[{}, {}]", "Box<{}>": "Box::new({})", "Option<{}>": "Some({})", "Rc<{}>": "Rc::new({})", "VecDeque<{}>": "VecDeque::from([{}, {}])",
    "Result<{}, i32>": "Ok({})", "({}, i32)": "({}, 1)", "(i32, {}, String)": "(1, {}, String::from(\"t\"))", "RefCell<{}>": "RefCell::new({})", "BTreeMap<i32, {}>": "BTreeMap::from([(1, {}), (2, {})])",
    "HashMap<i32, {}>": "HashMap::from([(1, {})])", "G<{}>": "G {{ t: {}, k: 1 }}", "P<{}>": "P({}, {})", "E<{}>": ("E::A({})", "E::B {{ x: {}, y: {} }}", "E::N"), "O<{}>": "O(vec![{}, {}])", "LinkedList<{}>": "LinkedList::from([{}, {}])",
    "Range<{}>": "{}..{}", "RangeInclusive<{}>": "{}..={}", "Reverse<{}>": "Reverse({})", "Pin<Box<{}>>": "Box::pin({})", "ManuallyDrop<{}>": "ManuallyDrop::new({})", "Bound<{}>": "Bound::Included({})", "Poll<{}>": "Poll::Ready({})",
    "ControlFlow<{}, i32>": "ControlFlow::Break({})", "Box<[{}]>": "vec![{}, {}].into_boxed_slice()", "Rc<[{}]>": "Rc::from(vec![{}, {}])", "OnceCell<{}>": "OnceCell::from({})",
    "std::vec::IntoIter<{}>": "vec![{}, {}].into_iter()", "array::IntoIter<{}, 2>": "[{}, {}].into_iter()", "iter::Once<{}>": "iter::once({})", "iter::Repeat<{}>": "iter::repeat({})", "Cow<'static, [{}]>": "Cow::Owned(vec![{}, {}])", "Arc<{}>": "Arc::new({})",
    "std::option::IntoIter<{}>": "Some({}).into_iter()", "std::collections::vec_deque::IntoIter<{}>": "VecDeque::from([{}, {}]).into_iter()", "iter::Peekable<std::vec::IntoIter<{}>>": "vec![{}, {}].into_iter().peekable()",
}
LEAVES = ["V", "V", "V", "W", "W", "D", "D", "C", "Box<Z>", "i32", "String"]


class Copies:
    def __init__(s, seed): s.r = random.Random(seed); s.k = 0; s.drops = s.r.random() < .5

    def c(s, *a): return s.r.choice(a)
    def ty(s, d=2): return s.c(*LEAVES) if d <= 0 or s.r.random() < .3 else s.hold(s.ty(d - 1))
    def hold(s, t, of=None): of = of or s.c(*OF); return (of, t)
    def name(s, t): return t if isinstance(t, str) else t[0].replace("{}", s.name(t[1]))

    def val(s, t):
        s.k += 1
        if isinstance(t, tuple):
            x = OF[t[0]]
            x = s.c(*x) if isinstance(x, tuple) else x
            return x.format(*[s.val(t[1]) for _ in range(x.replace("{{", "").replace("}}", "").count("{}"))])
        return {"C": f"C({s.k})", "V": f"V({s.k})", "W": f'W {{ n: {s.k}, s: "a".into() }}', "D": f"(Box::new({s.c('V', 'X')}({s.k})) as D)", "Box<Z>": f"Box::new(Z({s.k}))", "i32": str(s.k), "String": f'String::from("s{s.k}")'}[t]

    # Ways to a clone of `x: T`
    def one(s, x, t):
        n = s.name(t)
        return s.c(f"{x}.clone()", f"{x}.clone()", f"Clone::clone(&{x})", f"<{n} as Clone>::clone(&{x})", f"<{n}>::clone(&{x})", f"dup(&{x})", f"dup::<{n}>(&{x})", f"(&{x}).clone()", f"Some(&{x}).cloned()", f"Some(&{x}).map(Clone::clone)", f"Some(&{x}).map(|y| y.clone())",
                   f"own(&{x})", f"{x}.to_owned()", f"vec![{x}.clone(); 2]", f"[&{x}, &{x}].map(Clone::clone)", f"dup(&&{x}).clone()", f"iter::once(&{x}).cloned().next()", f"iter::repeat(&{x}).cloned().take(2).collect::<Vec<_>>()", f"Ok::<&{n}, i32>(&{x}).cloned()", f"dup2({x}.clone())",
                   f"(&{x}, 1).0.clone()", f"{{ let y = &{x}; y.clone() }}", f"{{ let y = &&{x}; (*y).clone() }}", f"Cow::Borrowed(&{x}).into_owned()", f"{{ let mut c = Cow::Borrowed(&{x}); c.to_mut(); c.into_owned() }}", f"array::from_fn::<_, 2, _>(|_| {x}.clone())",
                   f"iter::repeat_with(|| {x}.clone()).take(2).collect::<Vec<_>>()", f"Some(&{x}).into_iter().cloned().collect::<Vec<_>>()")

    # What a slice of them can do. `l` is a Vec<T>
    def many(s, l, t):
        n = s.name(t)
        i = lambda: s.r.randrange(3)
        return s.c(f"show({l}.clone());", f"show({l}.to_vec());", f"show({l}[1..].to_vec());", f"show(all(&{l}));", f"show({l}.iter().cloned().collect::<Vec<_>>());", f"show({l}.iter().cloned().rev().collect::<{s.c('Vec', 'VecDeque', 'LinkedList')}<_>>());",
                   f"show({l}.iter().cloned().{s.c('last()', 'nth(1)', 'skip(1).next()', 'step_by(2).collect::<Vec<_>>()', 'take(2).collect::<Vec<_>>()', 'enumerate().collect::<Vec<_>>()', 'peekable().peek()', 'fold(vec![], |mut l, x| { l.push(x); l })', 'zip([1, 2]).collect::<Vec<_>>()', 'next_back()', 'chain(None).collect::<Vec<_>>()', 'count()', 'size_hint()')});",
                   f"let e = {l}.to_vec(); {l}.extend_from_slice(&e); show(&{l});", f"{l}.extend_from_within({s.c('..', '1..', '..2', '1..2')}); show(&{l});", f"let e = {s.val(t)}; {l}.resize({s.r.randrange(6)}, e); show(&{l});", f"let e = {s.val(t)}; {l}.fill(e); show(&{l});",
                   f"let e = {s.val(('Vec<{}>', t))}; {l}[..2].clone_from_slice(&e); show(&{l});", f"let e = {s.val(('Vec<{}>', t))}; {l}.clone_from(&e); show(&{l});", f"let mut e = {s.val(('Vec<{}>', t))}; e.clone_from(&{l}); show(&e);", f"show([&{l}[..1], &{l}[1..]].concat());",
                   f"let e = {s.val(t)}; show([&{l}[..1], &{l}[1..]].join(&e));", f"show(vec![{s.val(t)}; {i()}]);", f"show(Rc::<[{n}]>::from(&{l}[..]));", f"show(Box::<[{n}]>::from(&{l}[..]));", f"show(Vec::<{n}>::from(&{l}[..2]));", f"show(Cow::from(&{l}[1..]).into_owned());",
                   f"let mut c = Cow::from(&{l}[..]); c.to_mut().pop(); show(&c); show(c.clone());", f"show({l}.iter().cloned().map(|x| x).collect::<Rc<[_]>>());", f"show(iter::repeat_n({s.val(t)}, {i()}).collect::<Vec<_>>());", f"show(iter::repeat({s.val(t)}).take({i()}).collect::<Vec<_>>());",
                   f"show({l}.clone().into_iter().cycle().take(5).collect::<Vec<_>>());", f"let it = {l}.drain(..1).collect::<Vec<_>>().into_iter(); show(many(&it)); show(it);", f"let mut q = VecDeque::from({l}); q.resize({s.r.randrange(6)}, {s.val(t)}); show(q);", f"show({l}.chunks(2).map(|c| c.to_vec()).collect::<Vec<_>>());",
                   f"let mut q: VecDeque<_> = {l}.iter().cloned().collect(); q.extend({l}.iter().cloned()); show(q.clone());", f"let a: [{n}; 2] = [{s.val(t)}, {s.val(t)}]; let mut b = a.clone(); b.clone_from(&a); show(b); show(a);", f"let mut it = {l}.clone().into_iter(); it.next(); show(it.clone()); show(it.as_slice().to_vec());",
                   f"let mut o = Some({s.val(t)}); o.clone_from(&{l}.iter().cloned().next()); show(o);", f"show({l}.first().cloned().unwrap_or_else(|| panic!()));", f"show({l}.iter().cloned().map(Some).collect::<Option<Vec<_>>>());", f"show({l}.splice(1..2, [{s.val(t)}].iter().cloned()).collect::<Vec<_>>()); show(&{l});",
                   f"let m: BTreeMap<_, _> = {l}.iter().cloned().enumerate().collect(); show(m.clone()); show(m.values().cloned().collect::<Vec<_>>());", f"show({l}.split_first().map(|(a, b)| (a.clone(), b.to_vec())));", f"show({l}.iter().flat_map(|x| [x.clone(), x.clone()]).collect::<Vec<_>>());", f"show({l}.iter().cloned().partition::<Vec<_>, _>(|_| true));")

    def st(s, d=2):
        k, t = s.r.randrange(20), s.ty(d)
        n, x = s.name(t), s.val(t)
        if k < 5: return f"let x: {n} = {x}; show({s.one('x', t)}); show(x);"
        if k < 7: return f"let x: {n} = {x}; show({s.one('x', t)}); show({s.one('x', t)}); show(x);"
        if k < 12: t = s.ty(1); return f"let mut l: Vec<{s.name(t)}> = {s.val(('Vec<{}>', t))}; l.push({s.val(t)}); {s.many('l', t)}"
        if k < 14: return f"let mut x: {n} = {x}; let y: {n} = {s.val(t)}; {s.c('x.clone_from(&y)', 'from(&mut x, &y)', 'Clone::clone_from(&mut x, &y)', f'<{n} as Clone>::clone_from(&mut x, &y)', '(&mut x).clone_from(&y)', 'x = y.clone()')}; show(x); show(y);"
        if k == 14: return f"let mut r: {s.c('Rc', 'Arc')}<{n}> = {s.val(t)}.into_(); let q = r.clone(); show({{ let x: &{n} = $::make_mut(&mut r); x }}); show(&q); show($::make_mut(&mut r)); show(r); show($::unwrap_or_clone(q));".replace("r: Rc<", "r: $<").replace("r: Arc<", "r: $<").replace("$", s.c("Rc", "Arc"))
        if k == 15: return f"let r = Rc::new({x}); let q = r.clone(); show(Rc::unwrap_or_clone(r)); show(Rc::unwrap_or_clone(q));"
        if k == 16: return s.c(f"let x: {n} = {x}; let f = move || x.clone(); show(f.clone()()); show(twice(&f));", f"let x: {n} = {x}; by(move || x);", f"let (x, y): ({n}, i32) = ({x}, 3); let f = move |k: i32| (x.clone(), k + y); let g = (f.clone(), f.clone()).0; show(g(1)); show(f(2));", f"let x: {n} = {x}; let f = [1, 2].into_iter().map(move |i| (i, x.clone())); show(f.clone().collect::<Vec<_>>()); show(f.count());", f"let it = {s.val(('Vec<{}>', t))}.into_iter().chain(Some({x})).skip(1); show(many(&it)); show(it.clone().zip([1, 2]).map(|(a, _)| a).collect::<Vec<_>>()); show(it.count());")
        if k == 17: return f"let c = RefCell::new({x}); show(c.borrow().clone()); {s.c('show(c.clone());', 'let d = c.clone(); d.swap(&c); show(d);', 'let y = c.borrow().clone(); let z = c.replace(y); show(z);')} show(c);"
        if k == 18: return f"let g: G<{n}> = G {{ t: {x}, k: 2 }}; let h = G {{ k: 3, ..g.clone() }}; show(&h); let G {{ t, .. }} = h.clone(); show(t); show(g.t.clone()); show([&g.t, &h.t].map(|t| t.clone()));"
        return f"let mut m: BTreeMap<V, {n}> = BTreeMap::new(); m.insert(V(1), {x}); m.insert(V(2), {s.val(t)}); show({s.c('m.clone()', 'm.iter().map(|(k, v)| (k.clone(), v.clone())).collect::<Vec<_>>()', 'm.keys().cloned().collect::<Vec<_>>()', 'm.entry(V(1).clone()).or_insert_with(|| panic!()).clone()', 'm.range(V(2)..).map(|(_, v)| v.clone()).collect::<Vec<_>>()', 'm.get(&V(1)).cloned()', 'm.first_key_value().map(|(k, v)| (k.clone(), v.clone()))', 'm.clone().into_values().collect::<Vec<_>>()')}); show(m);"

    def prog(s):
        out = [HEAD]
        if s.drops:
            for t, x in ("V", "self.0"), ("W", "self.n"), ("X", "self.0"), ("Z", "self.0"): out.append(f"impl Drop for {t} {{ fn drop(&mut self) {{ print!(\"~{t}{{}} \", {x}); }} }}\n")
        n = 24
        for i in range(n): out.append(f"fn f{i}() {{ {s.st()} }}\n".replace(".into_()", ".into()"))
        out.append('''fn main() {
  panic::set_hook(Box::new(|i| { print!("P{} ", i.location().unwrap().line()); }));
''')
        for i in range(n): out.append(f'  for b in 0..{s.c(3, 5)} {{ print!("f{i}.{{b}}: "); BOMB.set(b); let r = panic::catch_unwind(f{i}); println!("{{}}", r.is_ok()); }}\n')
        return "".join(out) + "}\n"
