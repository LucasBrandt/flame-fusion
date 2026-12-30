"""Futures by hand: executors, join and select, futures that are dropped half way or never polled, what lives across an `.await`, what
`async` blocks, functions and closures take along, and the order in which all of it goes. With a panic at each step.
"""
import random

HEAD = '''#![allow(warnings)]
use std::{cell::{Cell, RefCell}, collections::VecDeque, fmt::Debug, future::{self, Future, IntoFuture}, panic::{self, AssertUnwindSafe}, pin::{pin, Pin}, rc::Rc, sync::{atomic::{AtomicUsize, Ordering::SeqCst}, Arc}, task::{Context, Poll, Wake, Waker}};
thread_local!(static N: Cell<i32> = Cell::new(0));
fn t(s: &str) { print!("{s};"); N.with(|n| { n.set(n.get() - 1); if n.get() == 0 { print!("!!"); panic!("tick") } }) }
fn show<T: Debug>(x: T) { print!("{x:?} "); t("") }
#[derive(Debug, PartialEq)] struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } } impl D { fn val(&self) -> i32 { self.0 } }
#[derive(Debug)] struct S { a: D, b: D, n: i32 }
fn d(n: i32) -> D { print!("+{n} "); D(n) } fn ds(n: i32) -> S { S { a: D(n), b: D(n + 1), n } }
struct W(AtomicUsize); impl Wake for W { fn wake(self: Arc<Self>) { self.0.fetch_add(1, SeqCst); } fn wake_by_ref(self: &Arc<Self>) { self.0.fetch_add(100, SeqCst); } }
fn block_on<F: Future>(f: F) -> F::Output { let w = Arc::new(W(AtomicUsize::new(0))); let k = Waker::from(w.clone()); let mut cx = Context::from_waker(&k); let mut f = pin!(f); for i in 0..40 { if let Poll::Ready(x) = f.as_mut().poll(&mut cx) { print!("[{} {}] ", i, w.0.load(SeqCst)); return x; } print!(". "); } panic!("stuck") }
fn some_polls<F: Future>(f: F, n: usize) -> Option<F::Output> { let mut cx = Context::from_waker(Waker::noop()); let mut f = Box::pin(f); for _ in 0..n { if let Poll::Ready(x) = f.as_mut().poll(&mut cx) { return Some(x); } print!(". "); } print!("give up "); None }
struct Yi { left: u32, id: i32 } impl Future for Yi { type Output = i32; fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<i32> { print!("y{} ", self.id); if self.left == 0 { return Poll::Ready(self.id); } self.left -= 1; if self.left % 2 == 0 { cx.waker().wake_by_ref() } else { cx.waker().clone().wake() } Poll::Pending } } impl Drop for Yi { fn drop(&mut self) { print!("~y{}:{} ", self.id, self.left); } }
fn yi(left: u32, id: i32) -> Yi { Yi { left, id } }
type Bf<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;
struct Join<'a, A, B>(Bf<'a, A>, Bf<'a, B>, Option<A>, Option<B>); impl<A: Unpin, B: Unpin> Future for Join<'_, A, B> { type Output = (A, B); fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<(A, B)> { let me = &mut *self; if me.2.is_none() { if let Poll::Ready(x) = me.0.as_mut().poll(cx) { me.2 = Some(x); } } if me.3.is_none() { if let Poll::Ready(x) = me.1.as_mut().poll(cx) { me.3 = Some(x); } } if me.2.is_some() && me.3.is_some() { Poll::Ready((me.2.take().unwrap(), me.3.take().unwrap())) } else { Poll::Pending } } }
#[derive(Debug)] enum Ei<A, B> { L(A), R(B) }
struct Sel<A, B>(Option<A>, Option<B>); impl<A: Future + Unpin, B: Future + Unpin> Future for Sel<A, B> { type Output = Ei<(A::Output, B), (B::Output, A)>; fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { if let Poll::Ready(x) = Pin::new(self.0.as_mut().unwrap()).poll(cx) { return Poll::Ready(Ei::L((x, self.1.take().unwrap()))); } if let Poll::Ready(x) = Pin::new(self.1.as_mut().unwrap()).poll(cx) { return Poll::Ready(Ei::R((x, self.0.take().unwrap()))); } Poll::Pending } }
async fn race<A: Debug, B: Debug>(a: impl Future<Output = A>, b: impl Future<Output = B>) -> i32 { let (a, b) = (Box::pin(a), Box::pin(b)); match Sel(Some(a), Some(b)).await { Ei::L((x, rest)) => { show(x); drop(rest); 1 } Ei::R((x, _rest)) => { show(x); 2 } } }
fn join<'a, A, B>(a: impl Future<Output = A> + 'a, b: impl Future<Output = B> + 'a) -> Join<'a, A, B> { Join(Box::pin(a), Box::pin(b), None, None) }
struct All<'a, T>(Vec<(Option<Bf<'a, T>>, Option<T>)>); impl<T: Unpin> Future for All<'_, T> { type Output = Vec<T>; fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Vec<T>> { let mut left = 0; for (f, x) in self.0.iter_mut() { if let Some(g) = f { match g.as_mut().poll(cx) { Poll::Ready(y) => { *x = Some(y); *f = None; } Poll::Pending => left += 1 } } } if left > 0 { return Poll::Pending; } Poll::Ready(self.0.iter_mut().map(|x| x.1.take().unwrap()).collect()) } }
struct Ex<'a> { q: VecDeque<(i32, Bf<'a, ()>)> } impl<'a> Ex<'a> { fn new() -> Self { Ex { q: VecDeque::new() } } fn spawn(&mut self, id: i32, f: impl Future<Output = ()> + 'a) { self.q.push_back((id, Box::pin(f))); } fn run(&mut self, most: usize) { let mut cx = Context::from_waker(Waker::noop()); for _ in 0..most { let Some((id, mut f)) = self.q.pop_front() else { print!("idle "); return }; print!("<{id} "); match f.as_mut().poll(&mut cx) { Poll::Ready(()) => print!("done{id}> "), Poll::Pending => { print!("wait{id}> "); self.q.push_back((id, f)); } } } } }
struct Ch(RefCell<VecDeque<D>>); impl Ch { fn put(&self, x: D) { self.0.borrow_mut().push_back(x); } fn get(&self) -> impl Future<Output = D> + '_ { future::poll_fn(move |_| match self.0.borrow_mut().pop_front() { Some(x) => Poll::Ready(x), None => Poll::Pending }) } }
trait Svc { const ID: i32; async fn call(&self, x: D) -> i32; fn twice(&self, n: i32) -> impl Future<Output = i32> { async move { let a = self.call(D(n)).await; a + self.call(D(n + 1)).await } } }
struct Sa(D); impl Svc for Sa { const ID: i32 = 1; async fn call(&self, x: D) -> i32 { let _g = d(Self::ID + 700); yi(1, x.0).await + self.0.0 } } struct Sb; impl Svc for Sb { const ID: i32 = 2; async fn call(&self, x: D) -> i32 { drop(x); yi(0, 71).await } fn twice(&self, n: i32) -> impl Future<Output = i32> { t("tw"); future::ready(n) } }
struct Into3(D); impl IntoFuture for Into3 { type Output = i32; type IntoFuture = Yi; fn into_future(self) -> Yi { yi(1, self.0.0) } }
async fn two(a: D, b: D) -> i32 { t("two"); yi(1, a.0).await; b.0 }
async fn odd(_: D, (x, _): (D, D), S { a, .. }: S, ref r: D) -> i32 { t("odd"); yi(1, 80).await; x.0 + a.0 + r.0 }
async fn lend(a: &D, n: u32) -> i32 { let _g = d(a.0 + 500); yi(n, a.0).await }
async fn res(ok: bool, n: i32) -> Result<D, i32> { yi(1, n).await; if ok { Ok(d(n)) } else { Err(n) } }
fn boxed(n: i32) -> Bf<'static, i32> { Box::pin(async move { let _x = d(n); if n > 902 { return n; } let y = boxed(n + 1).await; y + 1 }) }
fn plain(x: D) -> impl Future<Output = i32> { t("plain"); async move { let r = &x; yi(1, r.0).await; r.0 } }
'''


class Futures:
    def __init__(s, seed):
        s.r = random.Random(seed)
        s.k = s.v = 0
        s.edition = s.c("2021", "2024", "2021", "2018")

    def c(s, *a): return s.r.choice(a)
    def num(s): s.k += 1; return s.k * 10
    def name(s, p): s.v += 1; return f"{p}{s.v}"

    def use(s, kinds=("D", "S", "i32")):
        have = [v for v in s.vars if v[1] in kinds and v[0] not in s.gone]
        return s.r.choice(have) if have else None

    # A future of an i32, for `.await`.
    def fut(s, d=2):
        k = s.r.randrange(24)
        n = s.num()
        if d <= 0: k = s.r.randrange(8)
        if k < 3: return f"yi({s.r.randrange(3)}, {n})"
        if k == 3: return f"two({s.dval()}, {s.dval()})"
        if k == 4: return f"odd({s.dval()}, (D({n}), D({n + 1})), ds({n + 2}), {s.dval()})"
        if k == 5:
            v = s.use(("D",))
            return f"lend(&{v[0] if v else f'd({n})'}, {s.r.randrange(3)})"
        if k == 6: return s.c(f"plain({s.dval()})", f"Into3({s.dval()})" if s.r.random() < .5 else f"future::ready({n})", f"boxed({s.c(900, 901, 903)})", f"Box::pin(yi(1, {n}))")
        if k == 7: return s.c(f"Sa(D({n})).call({s.dval()})", f"Sb.call({s.dval()})", f"Sa(D({n})).twice({n})", f"Sb.twice({n})")
        if k < 14: return s.block(d - 1)
        if k == 14: return f"race({s.fut(d - 1)}, {s.fut(d - 1)})"
        if k == 15: return f"async {{ let (a, b) = join({s.fut(d - 1)}, {s.fut(d - 1)}).await; show((&a, &b)); a - b }}" if s.r.random() < .6 else f"async {{ join({s.fut(d - 1)}, {s.fut(d - 1)}).await.1 }}"
        if k == 16: return f"async {{ let v: Vec<Bf<i32>> = vec![{', '.join(f'Box::pin({s.inf(s.fut(d - 1))})' for _ in range(s.r.randrange(1, 4)))}]; let r = All(v.into_iter().map(|f| (Some(f), None)).collect()).await; show(&r); r[0] }}"
        if k == 17: return f"async {{ match race({s.fut(d - 1)}, future::pending::<i32>()).await {{ 1 => {s.fut(0)}.await, x => x }} }}"
        if k == 18: return f"(async |x: D| {{ {s.stmts(1)} yi(1, x.0).await }})({s.dval()})" if s.edition != "2018" else s.fut(0)
        if k == 19: return f"(|x: D| async move {{ {s.stmts(0)} yi(1, x.0).await }})({s.dval()})"
        if k == 20: return f"async {{ let r: Result<i32, i32> = async {{ let a = res({s.c('true', 'false')}, {n}).await?; {s.stmts(0)} let b = res({s.c('true', 'false')}, {n + 1}).await?; Ok(a.0 + b.0) }}.await; show(&r); r.unwrap_or(5) }}"
        if k == 21: return f"async {{ let f = {s.fut(d - 1)}; let mut f = pin!({s.inf('f')}); {s.stmts(0)} f.as_mut().await }}"
        if k == 22: return f"async {{ let mut f = Box::pin({s.inf(s.fut(d - 1))}); let x = future::poll_fn(|cx| Poll::Ready(f.as_mut().poll(cx).is_ready())).await; show(x); if x {{ 1 }} else {{ {s.c('f.await', 'drop(f); 2', '3')} }} }}"
        return f"(if {s.c('true', 'false')} {{ Box::pin({s.inf(s.fut(d - 1))}) as Bf<i32> }} else {{ Box::pin({s.inf(s.fut(d - 1))}) }})"

    def inf(s, f): return f"{f}.into_future()" if f.startswith("Into3") or f == "f" else f

    def dval(s):
        v = s.use(("D",)) if s.r.random() < .4 else None
        if v:
            s.gone.add(v[0])
            return v[0]
        return s.c(f"d({s.num()})", f"D({s.num()})")

    def block(s, d):
        save, gone = list(s.vars), set(s.gone)
        move = s.r.random() < .5
        body = s.stmts(s.r.randrange(0, 4), d)
        out = f"async {'move ' if move else ''}{{ {body} {s.tail(d)} }}"
        s.vars = save
        return out

    def tail(s, d):
        v = s.use(("i32",))
        w = s.use(("D", "S"))
        return s.c(f"{s.fut(d)}.await", f"{s.fut(d)}.await", v[0] if v else str(s.num()), f"{w[0]}.{'0' if w[1] == 'D' else 'b.0'}" if w else "0", f"{s.fut(d)}.await + {s.fut(0)}.await", f"lend(&d({s.num()}), 1).await", f"{{ let _z = d({s.num()}); {s.fut(0)}.await }}")

    def stmts(s, n, d=1): return " ".join(x for x in (s.st(d) for _ in range(n)) if x)

    def st(s, d):
        k = s.r.randrange(27)
        n = s.num()
        if k < 4:
            v, t = s.name("v"), s.c("D", "D", "S")
            s.vars.append((v, t))
            return f"let {s.c('', 'mut ')}{v} = {f'd({n})' if t == 'D' else f'ds({n})'};"
        if k < 8:
            v = s.name("v")
            x = f"let {v} = {s.fut(d)}.await;"
            s.vars.append((v, "i32"))
            return x + s.c("", f" show({v});")
        if k == 8: return f"{s.fut(d)}.await;"
        if k == 9:
            v = s.use()
            return f"show(&{v[0]});" if v else 't("s");'
        if k == 10:
            v = s.use(("D", "S"))
            if not v: return ""
            s.gone.add(v[0])
            return s.c(f"drop({v[0]});", f"let _m = {v[0]};")
        if k == 11: return s.c(f"let _ = {s.fut(d)};", f"let {s.name('_f')} = {s.fut(d)};", f"drop({s.fut(d)});")
        if k == 12: return f"show(two(d({n}), D({n + 1})).await + yi(1, {n + 2}).await);"
        if k == 13: return f"match {s.fut(d)}.await {{ x if x % {s.r.randrange(2, 5)} == 0 => {{ {s.st(d - 1) if d > 0 else ''} }} x => {{ {s.st(d - 1) if d > 0 else ''} show(x); }} }}"
        if k == 14: return f"if lend(&d({n}), {s.r.randrange(2)}).await > {n - 5} {{ {s.st(d - 1) if d > 0 else ''} }} else {{ t(\"else\"); }}"
        if k == 15: return f"for i in 0..{s.r.randrange(1, 4)} {{ let g = d({n} + i); {s.c('', f'if i == 1 {{ {s.c(chr(98) + chr(114) + chr(101) + chr(97) + chr(107), chr(99) + chr(111) + chr(110) + chr(116) + chr(105) + chr(110) + chr(117) + chr(101))}; }}')} yi(1, i).await; {s.st(d - 1) if d > 0 and s.r.random() < .3 else ''} }}"
        if k == 16: return f"let mut c = 0; while yi(1, c).await < {s.r.randrange(1, 4)} {{ c += 1; }}"
        if k == 17: return f"if let Ok(x) = res({s.c('true', 'false')}, {n}).await {{ yi(1, 5).await; show(&x); }} else {{ yi(0, 6).await; }}"
        if k == 18: return f"let Ok({s.name('e')}) = res({s.c('true', 'true', 'false')}, {n}).await else {{ return {n}; }};" if s.inner else ""
        if k == 19:
            c = s.name("c")
            return f"let {c} = Ch(RefCell::new(VecDeque::new())); let r = join(async {{ let x = {c}.get().await; let y = {c}.get().await; show((&x, &y)); x }}, async {{ {c}.put(d({n})); yi({s.r.randrange(3)}, {n + 1}).await; {c}.put(d({n + 2})); {c}.put(D({n + 3})); }}).await; show(r.0);"
        if k == 20: return f"let _t = (d({n}), {s.fut(0)}.await, d({n + 1}));"
        if k == 21: return f"let s{s.v} = S {{ a: d({n}), n: {s.fut(0)}.await, b: d({n + 1}) }};"
        if k == 22: return f"{{ let _i = d({n}); {s.fut(d)}.await; }}"
        if k == 23: return f"some_polls({s.inf(s.fut(d))}, {s.r.randrange(0, 4)});"
        if k == 24:
            f = s.name("f")
            return f"let {f} = {s.fut(d)}; t(\"made\"); {f}.await;"
        if k == 25:
            v = s.use(("S",))
            if not v: return ""
            s.gone.add(v[0])
            return f"let f = async {s.c('', 'move ')}{{ show(&{v[0]}.a); {s.c('', 'yi(1, 3).await;')} drop({v[0]}.b); }}; t(\"part\"); {s.c('f.await;', 'drop(f);', 'join(f, yi(1, 4)).await;')} t(\"after\");"
        return s.c('t("s");', f"let _r = &d({n});", f"let x = &d({n}); yi(1, 9).await; show(x);")

    def fn(s, i):
        s.vars, s.gone, s.inner = [], set(), True
        k = s.r.randrange(10)
        if k < 5: x = f"show(block_on({s.inf(s.block(3))}));"
        elif k < 7: x = f"show(some_polls({s.inf(s.fut(3))}, {s.r.randrange(0, 5)}));"
        elif k < 9:
            s.inner = False
            jobs = " ".join(f"e.spawn({j}, async {s.c('', 'move ')}{{ {s.stmts(s.r.randrange(1, 4), 2)} }});" for j in range(s.r.randrange(1, 4)))
            pre = s.c("", "", f"let o = d({s.num()});")
            x = f"{pre} let mut e = Ex::new(); {jobs} e.run({s.r.randrange(1, 14)}); t(\"ran\"); {s.c('', 'drop(e);')}"
        else:
            a = s.name("a")
            x = f"async fn {a}({s.c('x: D', '_x: D', '(x, _): (D, D)', 'mut x: D')}, n: i32) -> i32 {{ {s.stmts(2, 2)} {s.tail(1)} }} show(block_on(async {{ {a}({'(D(1), D(2))' if False else 'ARG'}, 3).await }}));"
            x = x.replace("ARG", "(d(1), d(2))" if "(x, _)" in x else "d(1)")
        return f"fn f{i}() {{ {x} t(\"end\"); }}"

    def prog(s):
        out = [f"// edition: {s.edition}\n", HEAD]
        n = 16
        for i in range(n): out.append(s.fn(i) + "\n")
        # Whole first, and then once for each thing it does, with that one panicking.
        out.append('''fn all(name: &str, f: fn()) { for n in 0..30 { print!("{name} {n}: "); N.with(|x| x.set(n)); let r = panic::catch_unwind(f); let done = n > 0 && N.with(|x| x.replace(0)) > 0; println!("{}", if r.is_ok() { "ok" } else { "caught" }); if done { break; } } }
fn main() {
  panic::set_hook(Box::new(|_| {}));
''')
        out += [f'  all("f{i}", f{i});\n' for i in range(n)]
        return "".join(out) + "}\n"
