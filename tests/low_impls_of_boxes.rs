// Which impl it is, in programs that look at memory: a `Box<dyn W>` with one of its own, and an Option that lends its number.
#![allow(warnings)]

mod own {
    use std::rc::Rc;
    trait W {
        fn w(&self) -> String;
        fn d(&self) -> String {
            format!("dflt {}", self.w())
        }
    }
    impl W for u8 {
        fn w(&self) -> String {
            "u8".into()
        }
        fn d(&self) -> String {
            "d8".into()
        }
    }
    impl W for Box<dyn W> {
        fn w(&self) -> String {
            "w14".to_string()
        }
    }
    impl W for Rc<dyn W> {
        fn w(&self) -> String {
            "w15".to_string()
        }
    }
    fn dy(x: &dyn W) -> String {
        x.d() + &x.w()
    }
    fn g<T: W>(x: &T) -> String {
        x.d() + &x.w()
    }
    pub fn main() {
        let x: Box<dyn W> = Box::new(2u8);
        println!("{}", <Box<dyn W>>::d(&x));
        println!("{}", W::d(&x));
        println!("{}", x.d());
        println!("{}", dy(&x));
        println!("{}", g(&x));
        println!("{}", (*x).d());
        println!("{}", Some(&x).map(<Box<dyn W>>::d).unwrap());
        let x: Rc<dyn W> = Rc::new(2u8);
        println!("{}", <Rc<dyn W>>::d(&x));
        println!("{}", W::d(&x));
        println!("{}", x.d());
        println!("{}", dy(&x));
        println!("{}", g(&x));
        println!("{}", (*x).d());
        println!("{}", Some(&x).map(<Rc<dyn W>>::d).unwrap());
    }
}

mod lent {
    trait W {
        fn w(&self) -> String;
        fn m(&mut self) -> String {
            "m".into()
        }
    }
    impl W for bool {
        fn w(&self) -> String {
            "b".into()
        }
    }
    impl<T: W> W for &T {
        fn w(&self) -> String {
            format!("&{}", (**self).w())
        }
    }
    impl<T: W> W for Option<T> {
        fn w(&self) -> String {
            format!("o{}", self.as_ref().map_or(String::new(), |x| x.w()))
        }
    }
    fn g<T: W>(x: &T) -> String {
        x.w()
    }
    pub fn main() {
        let t = Some(true);
        let x = &t;
        println!("{} {} {}", g(&x), g(x), W::w(&&x));
        println!("{}", Some(&x).map(<&Option<bool>>::w).unwrap());
        println!("{}", g(&true));
        println!("{}", g(&&true));
        println!("{} {}", x.is_some(), x.as_ref().unwrap());
    }
}

mod sized {
    trait W {
        fn w(&self) -> String;
        fn d(&self) -> String {
            format!("dflt {}", self.w())
        }
    }
    impl W for u8 {
        fn w(&self) -> String {
            "w1".to_string()
        }
    }
    impl<T: W> W for Box<T> {
        fn w(&self) -> String {
            format!("w10({})", (&**self).w())
        }
        fn d(&self) -> String {
            format!("d10({})", (**self).d())
        }
    }
    impl W for Box<dyn W> {
        fn w(&self) -> String {
            "w14".to_string()
        }
    }
    fn f(x: u8) -> u8 {
        2
    }
    pub fn main() {
        println!("{}", std::mem::size_of::<Box<dyn W>>());
        let y = f as fn(u8) -> u8;
        let x: Box<dyn W> = Box::new(2u8);
        println!("3 {}", <Box<dyn W>>::d(&x));
        println!("3 {}", W::d(&x));
        println!("3 {}", x.d());
    }
}

mod places {
    use std::fmt;
    #[derive(Clone, Copy, PartialEq)]
    struct Q(Option<u32>);
    trait W {
        fn a(&self) -> usize;
        fn n(&self) -> u32;
    }
    impl W for Option<u32> {
        fn a(&self) -> usize {
            self.as_ref().map_or(0, |x| x as *const u32 as usize)
        }
        fn n(&self) -> u32 {
            *self.as_ref().unwrap() + self.iter().sum::<u32>()
        }
    }
    enum En {
        A(u32),
        B,
    }
    impl fmt::Display for En {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            match self {
                En::A(x) => {
                    let p: *const u32 = x;
                    write!(f, "{}", unsafe { *p })
                }
                En::B => write!(f, "B"),
            }
        }
    }
    impl En {
        fn p(&self) -> Option<*const u32> {
            match self {
                En::A(x) => Some(x),
                _ => None,
            }
        }
    }
    impl PartialEq for En {
        fn eq(&self, o: &En) -> bool {
            match (self.p(), o.p()) {
                (Some(a), Some(b)) => unsafe { *a == *b },
                (None, None) => true,
                _ => false,
            }
        }
    }
    pub fn main() {
        let o = Some(5u32);
        println!("{} {}", o.a() == o.as_ref().unwrap() as *const u32 as usize, o.n());
        let e = En::A(6);
        println!("{} {} {}", e, En::B, e == En::A(6));
        println!("{}", e.p() == e.p());
        println!(
            "{}",
            match &e {
                En::A(x) => Some(x as *const u32) == e.p(),
                _ => false,
            }
        );
        let b: Box<dyn W> = Box::new(Some(7));
        println!("{} {}", b.n(), b.a() == b.a());
    }
}

fn main() {
    own::main();
    lent::main();
    sized::main();
    places::main();
}
