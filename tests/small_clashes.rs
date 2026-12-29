// A variable called new, borrowed Cows, what thread_local! is given, temporaries of format! and println!.
mod named_new {
    #[derive(Debug, PartialEq, Clone)]
    enum J { Null, N(f64), O(Vec<(String, J)>) }
    impl std::ops::Index<&str> for J { type Output = J; fn index(&self, _: &str) -> &J { self } }
    impl std::ops::IndexMut<&str> for J {
        fn index_mut(&mut self, key: &str) -> &mut J {
            if *self == J::Null { *self = J::O(vec![]); }
            let J::O(m) = self else { panic!("cannot index {self:?} with {key:?}") };
            m.push((key.to_string(), J::Null));
            &mut m.last_mut().unwrap().1
        }
    }
    impl J {
        fn name(&self) -> &'static str { if *self == J::Null { "null" } else { "some" } }
        fn put(&mut self, x: &str) { self[x] = J::N(1.0); let n = self.name(); self[n]["q"] = J::Null; }
    }
    fn set(o: &mut Option<i32>) { *o = Some(o.map_or(1, |x| x + 1)); }
    struct R { new: std::ops::Range<i32> }
    pub fn main() {
        let mut new = J::Null;
        let x = "x";
        let me = "me";
        new[x][me] = J::N(2.0);
        new[me] = J::N(3.0);
        new.put("k");
        println!("{new:?}");
        let mut now = None;
        set(&mut now);
        let mut renew = Some(3);
        set(&mut renew);
        let mut new = Some(4);
        set(&mut new);
        println!("{now:?} {renew:?} {new:?}");
        let mut r = R { new: 0..5 };
        let e = &mut r.new.end;
        *e += 1;
        let mut new = 3;
        let f = &mut new;
        *f += 1;
        println!("{:?} {}", r.new, new);
    }
}

mod cows {
    use std::borrow::Cow;
    pub fn main() {
     let t=String::from("abc");
     println!("{}", [f(&t),g(&t),h(&t),i(t.clone()),m(&t), Cow::from(&t[..]), Cow::from(&t)].iter().map(|c| matches!(c, Cow::Borrowed(_)).to_string()).collect::<Vec<_>>().join(" "));
     println!("{} {}", matches!(k(b"ab"), Cow::Borrowed(_)), matches!(l(&vec![1]), Cow::Borrowed(_)));
        let s = String::from("hello");
        let v: Vec<Cow<str>> = vec![Cow::Borrowed(&s[1..]), Cow::Owned("x".to_string()), s[..2].into()];
        for l in &v {
            println!("{l} {}", if let Cow::Owned(_) = l { "owned" } else { "" });
            println!("{l} {}", matches!(l, Cow::Owned(_)));
        }
    }
    fn f(s: &str) -> Cow<'_, str> { s.into() }
    fn g(s: &str) -> Cow<'_, str> { s[1..].into() }
    fn h(s: &String) -> Cow<'_, str> { s.into() }
    fn i(s: String) -> Cow<'static, str> { s.into() }
    fn k(s: &[u8]) -> Cow<'_, [u8]> { s[1..].into() }
    fn l(s: &Vec<u8>) -> Cow<'_, [u8]> { s.into() }
    fn m(s: &str) -> Cow<'_, str> { s[1..].trim().into() }
}

mod locals {
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;
    #[derive(Debug, Default)] struct S { a: i32, b: Vec<u8> }
    thread_local!(static LOG: RefCell<Vec<String>> = RefCell::default());
    thread_local! { static N: RefCell<Vec<String>> = Default::default(); static M: RefCell<HashMap<u8, S>> = RefCell::default(); static C: Cell<u8> = Cell::default(); static D: Cell<Option<Box<S>>> = const { Cell::new(None) }; static O: S = S::default(); }
    pub fn main() {
        LOG.with_borrow_mut(|l| l.push("a".into()));
        N.with_borrow_mut(|l| l.push("b".into()));
        M.with_borrow_mut(|l| l.entry(3).or_default().a += 1);
        C.set(C.get() + 1);
        D.set(Some(Box::default()));
        println!("{:?} {:?} {:?} {:?} {:?} {}", LOG.take(), N.take(), M.take(), C.get(), D.take(), O.with(|o| o.b.len()));
    }
}

mod temporaries {
    struct L(&'static str);
    impl Drop for L { fn drop(&mut self) { println!("drop {}", self.0); } }
    impl L { fn n(&self) -> usize { self.0.len() } }
    fn show(s: String) { println!("show {s}"); }
    fn id<T>(t: T) -> T { println!("id"); t }
    pub fn main() { all();
        show(format!("{}", L("tail").n()));
        show(format!("{} {}", { let l = L("temp"); l.n() }, L("two").n()));
        println!("{}", L("three").n() + { let _x = L("inner"); 1 });
        let s = format!("{}", L("let").n()) + &id(String::from("x"));
        println!("{s}");
        if format!("{}", L("cond").n()).len() == id(1) { println!("then"); }
        show(L("arg").n().to_string());
        let v = vec![format!("{}", L("v1").n()), format!("{}", L("v2").n())];
        println!("{v:?}");
        match format!("{}", L("m").n()).as_str() { "1" => println!("arm"), _ => {} }
    }
    fn tail() { let _x = L("x"); println!("{}", L("t").n()) }
    fn tail2() -> String { let _x = L("x"); format!("{}", L("t").n()) }
    #[allow(dead_code)] fn all() { tail(); println!("{}", tail2()); let c = || print!("{}", L("c").n()); c(); for _ in 0..1 { eprint!("{}", L("e").n()) } }
}

fn main() {
    named_new::main();
    cows::main();
    locals::main();
    temporaries::main();
}
