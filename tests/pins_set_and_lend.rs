// What Pin has itself comes before what is pinned has by that name, however the Pin is reached.
mod in_a_field {
    use std::pin::Pin;
    struct Full { n: Option<u8> }
    struct D<B> { rx: Pin<Box<Option<B>>> }
    impl<B: std::fmt::Debug> D<B> {
        fn put(&mut self, b: B) { self.rx.set(Some(b)); }
        fn gone(&mut self) { self.rx.set(None); }
        fn show(&self) { println!("{:?}", self.rx); }
        fn asm(&mut self) -> Option<Pin<&mut B>> { self.rx.as_mut().as_pin_mut() }
    }
    pub fn main() {
        let mut d = D { rx: Box::pin(None) };
        d.put(4); d.show();
        if let Some(mut b) = d.asm() { b.set(5); }
        d.show();
        d.gone(); d.show();
        let mut p = Box::pin(Full { n: Some(1) });
        p.set(Full { n: Some(2) });
        println!("{:?}", p.n);
        let mut q = Box::pin(3);
        q.set(4);
        let n = *q; q.as_mut().set(n + 1);
        println!("{q}");
    }
}
mod other_sets {
    use std::pin::{pin, Pin};
    use std::cell::Cell;
    trait Tr { fn set(&mut self, x: i32); }
    #[derive(Debug)]
    struct S(i32);
    impl S { fn set(&self, s: S) { println!("mine {s:?}"); } }
    impl Tr for u8 { fn set(&mut self, x: i32) { println!("trait {x}"); } }
    pub fn main() {
        let c = Cell::new(1);
        Pin::new(&c).set(5);
        println!("{:?}", c);
        let mut c = Cell::new(1);
        let mut p = Pin::new(&mut c);
        p.set(Cell::new(7));
        println!("{:?}", p);
        let mut p = pin!(S(1));
        p.set(S(2));
        println!("{p:?}");
        let s = S(4);
        Pin::new(&s).set(S(3));
        let mut b = 3u8;
        let mut p = Pin::new(&mut b);
        p.set(4u8);
        println!("{p}");
        let r = &mut p;
        r.set(6u8);
        println!("{r}");
    }
}
mod drops {
    use std::cell::{Cell, RefCell};
    use std::ops::{Deref, DerefMut};
    use std::pin::{pin, Pin};
    struct Loud(u8);
    impl Drop for Loud { fn drop(&mut self) { println!("drop {}", self.0); } }
    impl Loud { fn set(&mut self, _: Loud) { println!("not this one"); } }
    struct Mine<T>(T);
    impl<T> Deref for Mine<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
    impl<T> DerefMut for Mine<T> { fn deref_mut(&mut self) -> &mut T { println!("on the way"); &mut self.0 } }
    trait Tr { fn set(&self, x: u8) { println!("trait {x}"); } fn say(&self) -> u8 { 9 } }
    impl Tr for Option<Loud> {}
    impl Tr for Loud { fn say(&self) -> u8 { self.0 } }
    struct Slot<B> { rx: Pin<Box<Option<B>>>, cells: Vec<Pin<Box<Cell<i32>>>> }
    impl<B> Slot<B> {
        fn put(&mut self, b: B) { self.rx.set(Some(b)); }
        fn gone(&mut self) { self.rx.set(None); }
    }
    fn refill<P: DerefMut<Target = u32>>(p: &mut Pin<P>) { let n = **p; p.set(n * 2); }
    pub fn main() {
        let mut s = Slot { rx: Box::pin(None), cells: vec![Box::pin(Cell::new(1)), Box::pin(Cell::new(2))] };
        s.put(Loud(1)); println!("-"); s.put(Loud(2)); println!("-"); s.gone(); println!("--");
        s.cells[1].set(Cell::new(7));
        println!("{:?}", s.cells);
        let mut b = Box::pin(Loud(3));
        b.set(Loud(4));
        println!("{}", b.0);
        let mut p = pin!(Loud(5));
        p.set(Loud(6));
        Pin::set(&mut p, Loud(7));
        println!("{}", p.say());
        let shared = RefCell::new(Box::pin(Loud(8)));
        shared.borrow_mut().set(Loud(9));
        println!("{}", shared.borrow().0);
        let mut m = Pin::new(Mine(5u32));
        m.set(6);
        println!("{}", *m);
        refill(&mut m); refill(&mut Pin::new(&mut 4)); refill(&mut Box::pin(3));
        println!("{}", *m);
        let mut d: Pin<Box<Box<dyn Tr>>> = Box::pin(Box::new(Loud(10)));
        d.set(Box::new(Loud(11)));
        println!("{}", d.say());
        let mut o = Mine(Box::pin(Some(3)));
        o.set(None);
        println!("{:?}", o.0);
        None::<Loud>.set(3);
        let c = Cell::new(1);
        let q = Pin::new(&c);
        q.set(2);
        println!("{c:?}");
    }
}
mod boxes {
    use std::pin::Pin;
    pub fn main() {
        let mut b = Box::new(Some(4));
        let r: &mut Option<i32> = b.as_mut();
        *r = Some(5);
        b.as_mut().take();
        println!("{b:?}");
        let mut p = Box::pin(Some(4));
        if let Some(mut x) = p.as_mut().as_pin_mut() { x.set(5); }
        println!("{p:?} {:?}", p.as_ref().as_pin_ref().map(|x| *x + 1));
        p.as_mut().set(None);
        println!("{p:?}");
        let mut p: Pin<Box<Result<u8, u8>>> = Box::pin(Ok(1));
        p.as_mut().set(Err(2));
        println!("{p:?} {:?}", p.as_ref().is_err());
    }
}
mod behind_deref {
    use std::pin::Pin;
    use std::ops::{Deref, DerefMut};
    struct Mine<T>(T);
    impl<T> Deref for Mine<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
    impl<T> DerefMut for Mine<T> { fn deref_mut(&mut self) -> &mut T { println!("on the way"); &mut self.0 } }
    fn f(o: &mut Mine<Pin<Box<Option<i32>>>>) { o.set(None); }
    pub fn main() {
        let mut o: Mine<Pin<Box<Option<i32>>>> = Mine(Box::pin(Some(3)));
        f(&mut o);
        println!("{:?}", o.0);
        let mut o = Mine(Box::pin(Some(3)));
        o.0.set(None);
        println!("{:?}", o.0);
        o.set(Some(3));
        println!("{:?}", o.0);
    }
}
mod inferred {
    struct Mine<T>(T);
    struct Named<T> { a: T }
    fn id<T>(t: T) -> T { t }
    pub fn main() {
        let mut o = Some(Box::pin(Some(3)));
        o.as_mut().unwrap().set(None);
        let mut o = id(Box::pin(Some(3)));
        o.set(None);
        let mut o = (Box::pin(Some(3)), 1);
        o.0.set(None);
        let mut o = Named { a: Box::pin(Some(3)) };
        o.a.set(None);
        let mut o = Mine(Box::pin(Some(3)));
        o.0.set(None);
    }
}
mod by_path {
    use std::pin::{Pin, pin};
    struct Loud(u8);
    impl Drop for Loud { fn drop(&mut self) { println!("drop {}", self.0); } }
    pub fn main() { more::go();
        let mut p = pin!(Loud(5));
        println!("{}", Pin::as_ref(&p).0);
        Pin::as_mut(&mut p).0 = 8;
        println!("{}", Pin::as_ref(&p).0);
        let mut n = pin!(3);
        *Pin::as_mut(&mut n) = 4;
        println!("{n}");
        let mut o = Box::pin(Some(4));
        *Pin::as_mut(&mut o) = None;
        println!("{:?}", o);
        Pin::as_mut(&mut o).set(Some(3));
        println!("{:?} {}", o, Pin::as_ref(&o).is_some());
    }
    mod more {
        use std::pin::Pin;
        pub struct Own(pub u8);
        impl Own { pub fn as_mut(&mut self) -> u8 { 1 } pub fn as_ref(&self) -> u8 { 2 } pub fn get_mut(&mut self) -> u8 { 3 } }
        impl AsRef<str> for Own { fn as_ref(&self) -> &str { "own" } }
        pub fn go() {
            let mut o = Own(5);
            let mut p = Pin::new(&mut o);
            println!("{}", p.as_mut().0); println!("{}", p.as_ref().0);
            let q = &mut p;
            q.as_mut().0 += 1;
            println!("{}", q.as_mut().0); println!("{}", q.as_ref().0);
            println!("{}", p.get_mut().as_mut());
            let mut s = String::from("ab");
            let mut p = Pin::new(&mut s);
            p.as_mut().push('c');
            let r = &mut p; r.as_mut().push('d');
            println!("{} {}", p.as_ref().len(), p);
            let v = vec![1]; let p = Pin::new(&v); println!("{:?} {}", p.as_ref(), p.as_ref().get_ref().len());
            let mut b = Box::pin(Own(7)); b.as_mut().0 = 8; println!("{}", b.as_ref().0);
        }
    }
}
fn main() {
    in_a_field::main();
    other_sets::main();
    drops::main();
    boxes::main();
    behind_deref::main();
    inferred::main();
    by_path::main();
}
