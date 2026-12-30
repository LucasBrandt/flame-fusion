"""Threads, scoped ones, channels, locks, poison, condition variables, barriers, things made once, thread locals: only what is the same on
every run. What a thread does goes into a log of its own, which `main` prints once it has joined that; where several threads
send or change the same thing, what is looked at does not depend on who was first.
"""
import random

HEAD = '''#![allow(warnings)]
use std::{cell::{Cell, RefCell}, collections::*, fmt::Debug, panic::{self, AssertUnwindSafe}, sync::{atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering::*}, mpsc::{self, channel, sync_channel, Receiver, RecvTimeoutError, Sender, SyncSender, TryRecvError, TrySendError}, *}, thread, time::Duration};
#[derive(Clone, Default)] struct Log(Arc<Mutex<String>>);
impl Log { fn say<T: Debug>(&self, x: T) { self.0.lock().unwrap_or_else(|e| e.into_inner()).push_str(&format!("{x:?} ")); } fn d(&self, n: i32) -> D { self.say(("+", n)); D(n, self.clone()) } fn to(&self, r: &Log, n: i32) -> D { self.say(("+", n)); D(n, r.clone()) } fn show(&self, name: &str) { let s = mem(&mut self.0.lock().unwrap_or_else(|e| e.into_inner())); print!("{name}[{}] ", s); } }
fn mem(s: &mut String) -> String { std::mem::take(s) }
struct D(i32, Log); impl Drop for D { fn drop(&mut self) { self.1.say(("~", self.0)); } } impl Debug for D { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "D{}", self.0) } }
fn show<T: Debug>(x: T) { print!("{x:?} "); }
fn why(e: Box<dyn std::any::Any + Send>) -> String { match e.downcast::<String>() { Ok(s) => *s, Err(e) => match e.downcast::<&str>() { Ok(s) => s.to_string(), Err(e) => match e.downcast::<i32>() { Ok(n) => format!("i32 {n}"), Err(_) => "?".into() } } } }
fn done<T: Debug>(r: thread::Result<T>) { match r { Ok(x) => print!("ok {x:?} "), Err(e) => print!("err {:?} ", why(e)) } }
struct Gate(Mutex<i32>, Condvar); impl Gate { fn new() -> Arc<Gate> { Arc::new(Gate(Mutex::new(0), Condvar::new())) } fn wait(&self, n: i32) { let mut g = self.0.lock().unwrap(); while *g < n { g = self.1.wait(g).unwrap(); } } fn wait_while(&self, n: i32) -> i32 { *self.1.wait_while(self.0.lock().unwrap(), |x| *x < n).unwrap() } fn go(&self, n: i32) { *self.0.lock().unwrap() = n; self.1.notify_all(); } }
thread_local!(static TL: Cell<i32> = Cell::new(5); static TR: RefCell<Vec<i32>> = const { RefCell::new(Vec::new()) });
'''


class Threads:
    def __init__(s, seed):
        s.r = random.Random(seed)
        s.k = s.v = 0
        s.edition = s.c("2021", "2024")

    def c(s, *a): return s.r.choice(a)
    def yes(s, p): return s.r.random() < p
    def num(s): s.k += 1; return s.k
    def name(s, p): s.v += 1; return f"{p}{s.v}"

    # What a thread does by itself, with a log `l`.
    def work(s, d=2):
        out = []
        for _ in range(s.r.randrange(0, 4)):
            n, x = s.num(), s.name("x")
            out.append([f"let {x} = l.d({n});", f"l.say({n});", f"let {x} = l.d({n}); drop({x});", f"let _ = l.d({n});", f"let {x} = vec![l.d({n}), l.d({n + 500})]; l.say(&{x});", f"TL.with(|c| c.set(c.get() + {n})); l.say(TL.get());",
                f"TR.with_borrow_mut(|v| v.push({n})); l.say(TR.with_borrow(|v| v.len()));", f"let {x} = panic::catch_unwind(AssertUnwindSafe(|| {{ let _a = l.d({n}); if k > {s.r.randrange(3)} {{ panic!(\"in{n}\"); }} {n} }})); l.say({x}.map_err(why));",
                f"for i in 0..{s.r.randrange(1, 4)} {{ let _y = l.d({n} * 10 + i); if i == k {{ {s.c('continue', 'break')}; }} l.say(i); }}", f"thread::yield_now();", f"l.say(thread::current().name().map(|n| n.len()));", f"l.say(thread::panicking());"][s.r.randrange(12)])
        if s.yes(.2): out.insert(s.r.randrange(len(out) + 1), f"if k {s.c('==', '>', '<')} {s.r.randrange(3)} {{ {s.quit()} }}")
        return " ".join(out)

    def quit(s): n = s.num(); return s.c(f'panic!("p{n}");', f'panic!("p{{}}", k + {n});', f"panic::panic_any({n}i32);", f'let v: Vec<i32> = vec![]; l.say(v[k as usize]);', f'None::<i32>.expect("e{n}");', f'l.d({n}); unreachable!();')

    def result(s): n = s.num(); return s.c(f"{n}", f"l.d({n})", f"vec![l.d({n}), l.d({n + 600})]", f"(k, l.d({n}))", f"Some(l.d({n}))", "()", f"TL.get()", f'format!("r{{k}}")')

    def st(s):
        i, n = s.name("a"), s.num()
        k = s.r.randrange(24)
        if k < 3: # threads with things of their own
            m = s.r.randrange(1, 4)
            own = s.yes(.6)
            how = s.c("thread::spawn", "thread::spawn", 'thread::Builder::new().name("nämed".into()).spawn')
            end = ".unwrap()" if "Builder" in how else ""
            return f"let mut hs = vec![]; for k in 0..{m} {{ let l = Log::default(); let m = l.clone(); {'let own = (l.d(%d), l.d(%d));' % (n, n + 700) if own else ''} hs.push(({how}(move || {{ {'&own;' if own else ''} {s.c('l.say(&own.0);', 'let own = own;', 'drop(own.1);', 'let (a, _) = own;', '&own;') if own else ''} {s.work()} {s.result()} }}){end}, m)); }} " + s.c(
                "for (h, m) in hs { let r = h.join(); m.show(\"t\"); done(r); m.show(\"after\"); }", "for (h, m) in hs.into_iter().rev() { done(h.join()); m.show(\"t\"); }", "let (hs, ms): (Vec<_>, Vec<_>) = hs.into_iter().unzip(); let rs: Vec<_> = hs.into_iter().map(|h| h.join()).collect(); for m in &ms { m.show(\"m\"); } for r in rs { done(r); } for m in &ms { m.show(\"end\"); }")
        if k < 5: # scoped
            joins = s.c("", 'let r = h.join(); m.show("j"); done(r);', "hs.push(h);")
            return f"let mut data = vec![{n}, 2, 3]; let mut cell = {n}; let ms: Vec<Log> = (0..3).map(|_| Log::default()).collect(); let r = panic::catch_unwind(AssertUnwindSafe(|| thread::scope(|sc| {{ {'let mut hs = vec![];' if 'push' in joins else ''} for (k, (x, m)) in data.iter_mut().zip(&ms).enumerate() {{ let k = k as i32; let h = sc.spawn(move || {{ let l = m.clone(); *x += k * 10; {s.work()} {s.result()} }}); {joins} }} {s.c('', 'sc.spawn(|| cell += 1);', f'let h = sc.spawn(|| {{ cell += 5; cell }}); show(h.join().is_ok());')} {'for h in hs { done(h.join()); }' if 'push' in joins else ''} {s.c('7', 'ms[0].clone(); 8')} }}))); done(r); for m in &ms {{ m.show(\"s\"); }} show((&data, cell));"
        if k < 9: # a channel with one sender
            make = s.c("channel()", "channel()", f"sync_channel({s.c(0, 1, 2, 10)})")
            some = s.r.randrange(1, 5)
            sends = s.c(f"for i in 0..{some} {{ tx.send(l.to(&r, {n} * 10 + i)).unwrap(); {s.c('', 'l.say(i);' if 'sync' not in make else '', 'if i == k { return; }', 'if i == k { panic!(\"stop\"); }')} }}", f"let v: Vec<_> = (0..{some}).map(|i| l.to(&r, i)).collect(); for x in v {{ if let Err(e) = tx.send(x) {{ l.say(e.0); }} }}")
            takes = s.c("for x in rx { show(&x); }", "for x in rx.iter() { show(x); } show(rx.recv().is_err());", "while let Ok(x) = rx.recv() { show(x.0); }", "let v: Vec<_> = rx.into_iter().collect(); show(v);", "loop { match rx.recv_timeout(Duration::from_secs(20)) { Ok(x) => show(x), Err(e) => { show(e); break; } } }", "show(rx.recv().ok()); let rest: Vec<_> = rx.iter().collect(); show(rest.len()); drop(rest);", "loop { match rx.try_recv() { Ok(x) => show(x), Err(TryRecvError::Empty) => thread::yield_now(), Err(e) => { show(e); break; } } }", "show(rx.iter().map(|d| d.0).sum::<i32>()); show(rx.try_recv().is_err());", "show(rx.iter().take(1).count()); for x in rx.iter() { show(x) }")
            return f"let k = {s.r.randrange(4)}; let (tx, rx) = {make}; let (l, r) = (Log::default(), Log::default()); let (m, q) = (l.clone(), r.clone()); let h = thread::spawn(move || {{ {sends} {s.c('drop(tx);', '', s.result())} }}); {takes} " + "done(h.join()); m.show(\"c\"); q.show(\"q\");".replace("done(h.join())", "show(h.join().map(|_| ()).map_err(why))")
        if k == 9: # several senders: in no order
            return f"let (tx, rx) = {s.c('channel()', 'sync_channel(1)')}; let hs: Vec<_> = (0..3).map(|k| {{ let tx = tx.clone(); thread::spawn(move || {{ for i in 0..{s.r.randrange(1, 5)} {{ tx.send((k, i)).unwrap(); }} k * 2 }}) }}).collect(); {s.c('drop(tx);', 'tx.send((9, 9)).unwrap(); drop(tx);')} let mut all: Vec<Vec<i32>> = vec![vec![]; 10]; for (k, i) in rx {{ all[k as usize].push(i); }} show(all); for h in hs {{ done(h.join()); }}".replace("tx.send((9, 9)).unwrap(); drop(tx); let mut", "let t2 = tx; thread::spawn(move || t2.send((9, 9)).unwrap()); let mut")
        if k == 10: # nobody listens any more, or nobody sends
            return s.c(f"let l = Log::default(); let (tx, rx) = channel(); tx.send(l.d({n})).unwrap(); tx.send(l.d({n + 1})).unwrap(); {s.c('show(rx.recv());', '')} drop(rx); l.show(\"gone\"); let e = tx.send(l.d(3)); show(&e); print!(\"{{}} \", e.as_ref().unwrap_err()); drop(e); l.show(\"x\");",
                f"let l = Log::default(); let (tx, rx) = sync_channel(1); show(tx.try_send(l.d({n})).is_ok()); match tx.try_send(l.d({n + 1})) {{ Err(TrySendError::Full(d)) => show((\"full\", d)), e => show(e.is_ok()) }} drop(rx); match tx.try_send(l.d(4)) {{ Err(e) => show(e), _ => {{}} }} l.show(\"y\");",
                "let (tx, rx) = channel::<i32>(); show(rx.try_recv()); show(rx.recv_timeout(Duration::from_millis(1))); let t2 = tx.clone(); drop(tx); show(rx.try_recv()); drop(t2); show(rx.try_recv()); show(rx.recv()); show(rx.recv_timeout(Duration::ZERO)); show(rx.try_iter().count());",
                f"let l = Log::default(); let (tx, rx) = channel(); for i in 0..3 {{ tx.send(l.d(i)).unwrap(); }} for x in rx.try_iter() {{ show(&x); {s.c('', 'if x.0 == 1 { break; }')} }} l.show(\"z\"); drop(tx); drop(rx); l.show(\"w\");")
        if k < 13: # a lock, and what becomes of it if somebody panics
            lock, get, put = s.c(("Mutex", "lock", "lock"), ("RwLock", "read", "write"))
            return f"let m = Arc::new({lock}::new(vec![{n}])); let hs: Vec<_> = (0..4).map(|k| {{ let m = m.clone(); thread::spawn(move || {{ {s.c('for _ in 0..20 { m.%s().unwrap()[0] += k; }' % put, 'let mut g = m.%s().unwrap(); g[0] += k; drop(g);' % put, '*m.%s().unwrap().first_mut().unwrap() += 1;' % put)} }}) }}).collect(); for h in hs {{ show(h.join().is_ok()); }} show(Arc::strong_count(&m)); show(&*m.{get}().unwrap()); let m2 = m.clone(); let r = thread::spawn(move || {{ let {s.c('mut g', 'g')} = m2.{s.c(get, put)}().unwrap(); {s.c('', 'drop(g);')} if {s.c('true', 'false')} {{ panic!(\"held\"); }} }}).join(); done(r); show(m.is_poisoned()); " + s.c(
                f"match m.{put}() {{ Ok(mut g) => {{ g.push(1); show(&*g); }} Err(e) => {{ print!(\"{{e}} \"); let mut g = e.into_inner(); g.push(2); show(&*g); }} }}", f"m.clear_poison(); show(m.{get}().map(|g| g.len()).is_ok());", f"show(m.{get}().unwrap_or_else(PoisonError::into_inner).len()); show(m.try_{get}().is_ok());", f"show(&m); show(Arc::try_unwrap(m).map(|m| m.into_inner().is_ok()).is_ok());")
        if k < 15: # taking turns
            return f"let g = Gate::new(); let l = Log::default(); let hs: Vec<_> = (0..3).map(|k| {{ let (g, l) = (g.clone(), l.clone()); thread::spawn(move || {{ for round in 0..{s.r.randrange(1, 4)} {{ {s.c('g.wait(round * 3 + k);', 'l.say(g.wait_while(round * 3 + k));')} while *g.0.lock().unwrap() != round * 3 + k {{ thread::yield_now(); }} l.say((round, k)); let _d = l.d(round * 10 + k); {s.c('drop(_d);', 'l.say(());drop(_d);')} g.go(round * 3 + k + 1); }} }}) }}).collect(); for h in hs {{ h.join().unwrap(); }} l.show(\"turns\"); show(*g.0.lock().unwrap());"
        if k == 15:
            return f"let b = Arc::new(Barrier::new(3)); let n = Arc::new(AtomicI32::new(0)); let hs: Vec<_> = (0..3).map(|k| {{ let (b, n) = (Arc::clone(&b), n.clone()); thread::spawn(move || {{ n.fetch_add(k + 1, SeqCst); let lead = b.wait().is_leader(); let seen = n.load(SeqCst); b.wait(); n.fetch_add(10, SeqCst); (lead, seen) }}) }}).collect(); let rs: Vec<_> = hs.into_iter().map(|h| h.join().unwrap()).collect(); show(rs.iter().filter(|r| r.0).count()); show(rs.iter().map(|r| r.1).collect::<Vec<_>>()); show(n);"
        if k == 16:
            o = s.name("O").upper()
            return s.c(f"static {o}: OnceLock<String> = OnceLock::new(); let c = Arc::new(AtomicUsize::new(0)); let hs: Vec<_> = (0..4).map(|_| {{ let c = c.clone(); thread::spawn(move || {o}.get_or_init(|| {{ c.fetch_add(1, SeqCst); \"once{n}\".to_string() }}).len()) }}).collect(); for h in hs {{ done(h.join()); }} show((c, {o}.get(), {o}.set(\"no\".into())));",
                f"static {o}: Once = Once::new(); let c = AtomicUsize::new(0); thread::scope(|s| for _ in 0..3 {{ s.spawn(|| {o}.call_once(|| {{ c.fetch_add(1, SeqCst); }})); }}); show((c, {o}.is_completed()));",
                f"static {o}: LazyLock<Mutex<Vec<i32>>> = LazyLock::new(|| Mutex::new(vec![{n}])); let hs: Vec<_> = (0..3).map(|k| thread::spawn(move || {o}.lock().unwrap().push(k))).collect(); for h in hs {{ h.join().unwrap(); }} let mut v = {o}.lock().unwrap().clone(); v.sort(); show(v);",
                f"static {o}: Once = Once::new(); let r = thread::spawn(|| {o}.call_once(|| panic!(\"first\"))).join(); done(r); show({o}.is_completed()); let r = panic::catch_unwind(|| {o}.call_once(|| ())); show(r.is_err()); {o}.call_once_force(|st| show(st.is_poisoned())); show({o}.is_completed());")
        if k == 17: return f"let a = Arc::new(Log::default().d({n})); let w = Arc::downgrade(&a); let h = thread::spawn({{ let a = a.clone(); move || (a.0, Arc::strong_count(&a) >= 1) }}); done(h.join()); show((Arc::strong_count(&a), Arc::weak_count(&a), w.upgrade().is_some())); let l = a.1.clone(); let h = thread::spawn(move || {s.c('Arc::try_unwrap(a).unwrap().0', 'a.0', 'Arc::into_inner(a).map(|d| d.0)')}); done(h.join()); show(w.upgrade().is_none()); l.show(\"arc\");"
        if k == 18: return f"let f = Arc::new(AtomicBool::new(false)); let g = f.clone(); let h = thread::spawn(move || {{ while !g.load(SeqCst) {{ thread::park(); }} {n} }}); f.store(true, SeqCst); h.thread().unpark(); done(h.join());"
        if k == 19: return f"TL.set({n}); TR.with_borrow_mut(|v| v.push({n})); let h = thread::spawn(|| {{ TL.set(TL.get() + 1); (TL.get(), TR.take()) }}); done(h.join()); show((TL.replace(5), TR.take()));"
        if k == 20: # one after the other, each hands on
            return f"let l = Log::default(); let (first, mut rx) = channel::<D>(); let mut hs = vec![]; for k in 0..{s.r.randrange(1, 4)} {{ let (tx, next) = channel(); let (from, l) = (std::mem::replace(&mut rx, next), l.clone()); hs.push(thread::spawn(move || {{ for x in from {{ if x.0 == k * 7 {{ continue; }} tx.send(D(x.0 + 1, x.1.clone())).unwrap(); }} k }})); }} for i in 0..3 {{ first.send(D(i, Log::default())).unwrap(); }} drop(first); for x in rx {{ show(x); }} for h in hs {{ done(h.join()); }} l.show(\"line\");"
        if k == 21: # asking and answering
            return f"let (ask, asked) = channel::<(i32, {s.c('Sender', 'Sender')}<Result<i32, String>>)>(); let h = thread::spawn(move || {{ let mut n = 0; for (x, back) in asked {{ n += 1; if x == {s.r.randrange(5)} {{ drop(back); continue; }} back.send(if x % 2 == 0 {{ Ok(x * n) }} else {{ Err(format!(\"odd {{x}}\")) }}).unwrap(); }} n }}); for i in 0..4 {{ let (tx, rx) = channel(); ask.send((i, tx)).unwrap(); show(rx.recv()); }} drop(ask); done(h.join());"
        if k == 22: return f"let n = AtomicI32::new({n}); let r: Vec<i32> = thread::scope(|s| {{ let hs: Vec<_> = (1..4).map(|k| s.spawn({{ let n = &n; move || {{ n.fetch_{s.c('add', 'sub', 'max', 'xor')}(k, Relaxed); k }} }})).collect(); hs.into_iter().map(|h| h.join().unwrap()).collect() }}); show((r, n.into_inner()));"
        return f"let r = thread::spawn(|| {{ let r = thread::spawn(|| {{ {s.c('panic!(\"inner\")', '5')} }}).join(); r.map(|x: i32| x + 1).map_err(why) }}).join(); show(r.map_err(why));"

    def fn(s, i): return f"fn f{i}() {{ " + " ".join("{ " + s.st() + " }" for _ in range(s.r.randrange(1, 4))) + " }\n"

    def prog(s):
        n = 14
        out = [f"// edition: {s.edition}\n", HEAD] + [s.fn(i) for i in range(n)]
        out.append('fn main() {\n  panic::set_hook(Box::new(|_| {}));\n')
        out += [f'  print!("f{i}: "); println!("{{}}", panic::catch_unwind(f{i}).is_ok());\n' for i in range(n)]
        return "".join(out) + "}\n"
