"""Iterators in chains: adapters on one another, asked from both ends, cut short, collected half way or left by a panic,
over things that print when they are made, cloned or dropped.

The items are of the types in `ITEM`; a chain is (text, item type, double-ended, exact size, Clone).
"""
import random

HEAD = '''#![allow(warnings)]
use std::{cell::Cell, collections::*, iter, panic};
thread_local!(static N: Cell<i32> = Cell::new(0));
fn tick() { N.with(|n| { n.set(n.get() - 1); if n.get() == 0 { print!("!! "); panic!("tick") } }) }
#[derive(Debug, PartialEq, PartialOrd, Eq, Ord, Hash)] struct D(i32);
impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0) } }
impl Clone for D { fn clone(&self) -> D { tick(); print!("c{} ", self.0); D(self.0 + 100) } }
fn d(n: i32) -> D { tick(); print!("+{n} "); D(n) }
fn ds(n: i32) -> Vec<D> { (0..n).map(|i| D(i)).collect() }
fn t(s: &str) { tick(); print!("{s} ") }
fn show<T: std::fmt::Debug>(x: T) { print!("{x:?} "); }
struct It { a: i32, b: i32 }
impl Iterator for It { type Item = D; fn next(&mut self) -> Option<D> { t("n"); if self.a < self.b { self.a += 1; Some(D(self.a - 1)) } else { None } } fn size_hint(&self) -> (usize, Option<usize>) { (0, Some((self.b - self.a) as usize)) } }
impl DoubleEndedIterator for It { fn next_back(&mut self) -> Option<D> { t("b"); if self.a < self.b { self.b -= 1; Some(D(self.b)) } else { None } } }
struct Gaps(Vec<Option<i32>>);
impl Iterator for Gaps { type Item = i32; fn next(&mut self) -> Option<i32> { t("g"); if self.0.is_empty() { None } else { self.0.remove(0) } } }
impl Drop for It { fn drop(&mut self) { print!("~It ") } }
'''


class Iters:
    def __init__(s, seed):
        s.r = random.Random(seed)
        s.n = 0

    def c(s, *a): return s.r.choice(a)
    def k(s): return s.r.choice([0, 1, 1, 2, 2, 3, 4])

    # (text, item, double-ended, exact, cloneable)
    def source(s, item=None):
        k = s.r.randrange(17) if item is None else {"i32": s.c(0, 1, 2, 3, 4), "D": s.c(5, 6, 7, 8, 9)}[item]
        n = s.r.randrange(0, 6)
        if k == 0: return f"(0..{n})", "i32", True, True, True
        if k == 1: return f"(1..={n})", "i32", True, False, True
        if k == 2: return "vec![%s].into_iter()" % ", ".join(str(s.r.randrange(9)) + ("i32" if i == 0 else "") for i in range(n + 1)), "i32", True, True, True
        if k == 3: return "[%s].into_iter()" % ", ".join(str(s.r.randrange(9)) + ("i32" if i == 0 else "") for i in range(n + 1)), "i32", True, True, True
        if k == 4: return "Gaps(vec![Some(1), Some(2), None, Some(3), None, None, Some(4)])", "i32", False, False, False
        if k in (5, 6): return f"ds({n}).into_iter()", "D", True, True, True
        if k == 7: return f"[{', '.join(f'D({i + 20})' for i in range(n + 1))}].into_iter()", "D", True, True, True
        if k == 8: return f"It {{ a: 0, b: {n} }}", "D", True, False, False
        if k == 9: return f"VecDeque::from(ds({n})).into_iter()", "D", True, True, True
        if k == 10: return f"vec![{', '.join(s.c('None', f'Some(D({i + 30}))') for i in range(n + 1))}, None::<D>].into_iter()", "O", True, True, True
        if k == 11: return f"vec![{', '.join(f'ds({s.k()})' for i in range(s.k() + 1))}].into_iter()", "V", True, True, True
        if k == 12: return '"añb c".chars()', "char", True, False, True
        if k == 13: return f"iter::repeat_with(|| d(5)).take({n})", "D", False, False, False
        if k == 14: return f"iter::successors(Some(1i32), |x| {{ t(\"s\"); (*x < 20).then(|| x * 2) }})", "i32", False, False, False
        if k == 15: return f"iter::once(D(40))", "D", True, True, True
        return s.c('"a b  c".split(\' \')', '"x,y".split(\',\')'), "str", s.c(1, 1) == 1, False, True

    # Closures over an item: from what to what.
    def small(s, item, x="x"): # a bool about `&item`
        p = {"i32": f"*{x} % {s.c(2, 3)} == {s.c(0, 1)}", "D": f"{x}.0 % {s.c(2, 3)} != {s.c(0, 1)}", "O": f"{x}.is_some()", "V": f"{x}.len() > {s.c(0, 1)}", "char": f"*{x} != 'b'", "str": f"!{x}.is_empty()"}.get(item)
        if p is None:
            a, b = item
            p = s.small(a, f"(&{x}.0)") if s.r.random() < .5 else s.small(b, f"(&{x}.1)")
        return p.replace("*(&", "*(&")

    def mapped(s, item): # (body with x: item, to)
        k = s.r.randrange(6)
        if item == "i32": return [("x + 1", "i32"), ("d(x)", "D"), ("if x % 2 == 0 { Some(d(x)) } else { None }", "O"), ("ds(x % 4)", "V"), ("(x, D(x))", ("i32", "D")), ("x * 2", "i32")][k]
        if item == "D": return [("x.0", "i32"), ("x", "D"), ("Some(x)", "O"), ("{ let y = x.clone(); vec![x, y] }", "V"), ("(x.0, x)", ("i32", "D")), ("{ t(\"m\"); x }", "D")][k]
        if item == "O": return [("x.is_some() as i32", "i32"), ("x.unwrap_or(D(9))", "D"), ("x.map(|y| D(y.0 + 1))", "O"), ("x.into_iter().collect::<Vec<D>>()", "V"), ("(1, x)", ("i32", "O")), ("x.map_or(0, |y| y.0)", "i32")][k]
        if item == "V": return [("x.len() as i32", "i32"), ("x.into_iter().next().unwrap_or(D(8))", "D"), ("x.into_iter().last()", "O"), ("x.into_iter().rev().collect::<Vec<D>>()", "V"), ("(2, x)", ("i32", "V")), ("x.iter().map(|y| y.0).sum::<i32>()", "i32")][k]
        if item == "char": return [("x as i32 % 100", "i32"), ("d(x.len_utf8() as i32)", "D"), ("x", "char")][k % 3]
        if item == "str": return [("x.len() as i32", "i32"), ("D(x.len() as i32)", "D"), ("x", "str")][k % 3]
        a, b = item
        return [("x.0", a), ("x.1", b), ("(x.1, x.0)", (b, a)), ("{ let (a, _) = x; a }", a), ("{ let (_, b) = x; b }", b), ("{ let (a, b) = x; drop(b); a }", a)][k]

    def eq(s, item): return True

    def ty(s, item):
        if isinstance(item, tuple): return f"({s.ty(item[0])}, {s.ty(item[1])})"
        return {"O": "Option<D>", "V": "Vec<D>", "str": "&str"}.get(item, item)

    def copy(s, item): return item in ("i32", "char", "str") or isinstance(item, tuple) and all(s.copy(x) for x in item)

    def adapt(s, c):
        x, item, de, es, cl = c
        k = s.r.randrange(27)
        if k < 3:
            b, to = s.mapped(item)
            return f"{x}.map(|x| {b})", to, de, es, cl and "d(" not in b and False
        if k < 5: return f"{x}.filter(|x| {{ t(\"f\"); {s.small(item)} }})", item, de, False, False
        if k == 5:
            b, to = s.mapped(item)
            return f"{x}.filter_map(|x| if {s.small(item, '(&x)')} {{ Some({b}) }} else {{ None }})", to, de, False, False
        if k == 6: return f"{x}.take({s.k()})", item, de and es, es, cl
        if k == 7: return f"{x}.skip({s.k()})", item, de and es, es, cl
        if k == 8: return f"{x}.step_by({s.k() + 1})", item, de and es, es, cl
        if k == 9: return f"{x}.take_while(|x| {{ t(\"tw\"); {s.small(item)} }})", item, False, False, False
        if k == 10: return f"{x}.skip_while(|x| {{ t(\"sw\"); {s.small(item)} }})", item, False, False, False
        if k == 11:
            b, to = s.mapped(item)
            return f"{x}.map_while(|x| if {s.small(item, '(&x)')} {{ Some({b}) }} else {{ None }})", to, False, False, False
        if k == 12: return f"{x}.inspect(|_| t(\"i\"))", item, de, es, False
        if k == 13: return f"{x}.enumerate().map(|(i, x)| (i as i32, x))", ("i32", item), de and es, es, False
        if k in (14, 15):
            y = s.chain(1)
            return (f"{x}.zip({y[0]})", (item, y[1]), de and es and y[2] and y[3], es and y[3], cl and y[4]) if s.depth(item) + s.depth(y[1]) < 3 else c
        if k in (16, 17):
            if item not in ("i32", "D"): return c
            y = s.source(item)
            if s.r.random() < .3:
                z = (y[0], y[1], y[2], y[3], y[4])
                if z[2]: y = (f"{z[0]}.rev()", *z[1:])
            return f"{x}.chain({y[0]})", item, de and y[2], False, cl and y[4]
        if k in (18, 19) and de: return f"{x}.rev()", item, de, es, cl
        if k == 20: return f"{x}.peekable()", item, de, es, False
        if k in (21, 22) and item in ("O", "V"): return f"{x}.flatten()", "D", de, False, cl
        if k == 23:
            if item == "i32": return f"{x}.flat_map(|x| {s.c('ds(x % 3)', '0..x % 3', 'It { a: 0, b: x % 3 }', '(x > 1).then(|| D(x))')})", None, de, False, False
            return c
        if k == 24: return f"{x}.scan(0, |st, x| {{ *st += 1; t(\"sc\"); if *st > {s.k() + 1} {{ None }} else {{ Some(({'*st'}, x)) }} }})", ("i32", item), False, False, False
        if k == 25: return f"{x}.fuse()", item, de, es, cl
        if k == 26 and cl: return f"{x}.cycle().take({s.r.randrange(8)})", item, False, False, cl
        return c

    def depth(s, item): return 1 + sum(s.depth(x) for x in item) if isinstance(item, tuple) else 0

    def chain(s, d):
        c = s.source()
        for _ in range(s.r.randrange(d + 1)):
            n = s.adapt(c)
            if n[1] is None: n = (n[0], "i32" if "0..x" in n[0].rsplit(".flat_map", 1)[1] else "D", *n[2:])
            if s.depth(n[1]) < 3: c = n
        return c

    def finish(s, x, item, de, es, own=True): # x: an iterator, by value
        d = "D" if item == "D" else None
        k = s.r.randrange(27)
        sm = lambda v="x": s.small(item, v)
        if k < 4: return f"show({x}.collect::<Vec<_>>());"
        if k == 4: return f"show({x}.count());"
        if k == 5: return f"show({x}.last());"
        if k == 6: return f"show({x}.nth({s.k()}));" if own else f"show({x}.nth({s.k()}));"
        if k == 7: return f"for x in {x} {{ t(\"b\"); if {sm('(&x)')} {{ {s.c('break', 'continue', 'show(x)')}; }} }}"
        if k == 8: return f"show({x}.fold(0, |a, x| {{ t(\"fo\"); a + 1 }}));"
        if k == 9: return f"let (a, b): (Vec<_>, Vec<_>) = {x}.partition(|x| {{ t(\"p\"); {sm()} }}); show(b); show(a);"
        if k == 10: return f"show({x}.any(|x| {{ t(\"an\"); {sm('(&x)')} }}));"
        if k == 11: return f"show({x}.all(|x| {{ t(\"al\"); {sm('(&x)')} }}));"
        if k == 12: return f"show({x}.find(|x| {{ t(\"fi\"); {sm()} }}));"
        if k == 13: return f"show({x}.position(|x| {{ t(\"po\"); {sm('(&x)')} }}));"
        if k == 14 and item in ("i32", "D", "char", "str", "O", "V"): return f"show({x}.{s.c('max', 'min')}());"
        if k == 15: return f"show({x}.{s.c('max_by_key', 'min_by_key')}(|x| {{ t(\"k\"); {sm()} }}));"
        if k == 16: return f"show({x}.reduce(|a, b| {{ t(\"r\"); if {sm('(&a)')} {{ a }} else {{ b }} }}));"
        if k == 17: return f"show({x}.try_fold(0, |a, x| {{ t(\"tf\"); if a > {s.k()} {{ Err(x) }} else {{ Ok(a + 1) }} }}));"
        if k == 18: return f"show({x}.try_for_each(|x| {{ t(\"te\"); if {sm('(&x)')} {{ Some(()) }} else {{ None }} }}));"
        if k == 19 and isinstance(item, tuple): return f"let (a, b): (Vec<_>, Vec<_>) = {x}.unzip(); show(a); show(b);"
        if k == 20 and item in ("O",): return f"show({x}.collect::<Option<Vec<D>>>());"
        if k == 21: return f"show({x}.map(|x| if {sm('(&x)')} {{ Ok(x) }} else {{ Err(D(77)) }}).collect::<Result<Vec<_>, D>>());"
        if k == 22 and item in ("i32", "D"): return f"show({x}.collect::<{s.c('BTreeSet', 'VecDeque', 'LinkedList', 'BinaryHeap')}<_>>().into_iter().map(|x| x).collect::<Vec<_>>());"
        if k == 23 and de: return f"show({x}.rfold(0, |a, x| {{ t(\"rf\"); a + 1 }}));"
        if k == 24 and de: return f"show({x}.rfind(|x| {{ t(\"rfi\"); {sm()} }}));"
        if k == 25 and de: return f"show({x}.nth_back({s.k()}));"
        if k == 26 and de and es: return f"show({x}.rposition(|x| {{ t(\"rp\"); {sm('(&x)')} }}));"
        if item == "D": return s.c(f"let mut v = ds(1); v.extend({x}); show(v);", f"let v: Box<[D]> = {x}.collect(); show(v);", f"show({x}.map(|x| (x.0 % 2, x)).collect::<BTreeMap<_, _>>());")
        return f"show({x}.eq(iter::empty()));" if item in ("i32", "char") else f"{x}.for_each(|x| {{ t(\"fe\"); show(x) }});"

    # Something with a `mut it` that is still wanted after.
    def step(s, item, de, es, peek):
        k = s.r.randrange(16)
        if peek and k < 6:
            return s.c("show(it.peek());", f"show(it.next_if(|x| {{ t(\"ni\"); {s.small(item)} }}));", "if let Some(x) = it.peek_mut() { t(\"pm\"); show(x); }", "show(it.peek().is_some());", f"while let Some(x) = it.next_if(|x| {s.small(item)}) {{ show(x); }}")
        if k < 3: return "show(it.next());"
        if k < 5 and de: return "show(it.next_back());"
        if k == 5: return f"show(it.by_ref().take({s.k()}).collect::<Vec<_>>());"
        if k == 6: return f"show(it.size_hint());" if es else "show(it.size_hint().0);"
        if k == 7 and es: return "show(it.len());"
        if k == 8: return s.finish("it.by_ref()", item, de, es, False)
        if k == 9: return f"let y = it.next(); t(\"y\"); drop(y);"
        if k == 10: return f"for x in &mut it {{ t(\"l\"); if {s.small(item, '(&x)')} {{ break; }} }}"
        if k == 11: return f"while let Some(x) = it.next() {{ t(\"w\"); if {s.small(item, '(&x)')} {{ show(x); break; }} }}"
        if k == 12 and de: return f"show(it.by_ref().rev().take({s.k()}).collect::<Vec<_>>());"
        if k == 13: return f"show(it.by_ref().zip(1..{s.k() + 1}).count());"
        if k == 14: return f"show(it.nth({s.k()}));"
        return "let _ = it.next();"

    def fn(s, i):
        x, item, de, es, cl = s.chain(4)
        if s.r.random() < .45: return f"fn f{i}() {{ {s.finish(x, item, de, es)} t(\"end\"); }}"
        peek = s.r.random() < .35 or x.endswith(".peekable()")
        if peek and not x.endswith(".peekable()"): x += ".peekable()"
        body = " ".join(s.step(item, de, es, peek) for _ in range(s.r.randrange(1, 5)))
        if cl and s.r.random() < .5 and not peek: body += " let c = it.clone(); show(c.count());"
        end = s.c("drop(it);", s.finish("it", item, de, es), s.finish("it", item, de, es), "")
        return f"fn f{i}() {{ let mut it = {x}; {body} t(\"--\"); {end} t(\"end\"); }}"

    def prog(s):
        out = [HEAD]
        n = 14
        for i in range(n): out.append(s.fn(i) + "\n")
        # Whole first, and then once for each thing it does, with that one panicking.
        out.append('''fn all(name: &str, f: fn()) { for n in 0..60 { print!("{name} {n}: "); N.with(|x| x.set(n)); let r = panic::catch_unwind(f); let done = n > 0 && N.with(|x| x.replace(0)) > 0; println!("{}", if r.is_ok() { "ok" } else { "caught" }); if done { break; } } }
fn main() {
  panic::set_hook(Box::new(|_| {}));
''')
        out += [f'  all("f{i}", f{i});\n' for i in range(n)]
        return "".join(out) + "}\n"
