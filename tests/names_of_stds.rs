// A Pin, a Box and others of the program's own, in modules, next to std's.
mod hw {
    #[derive(Debug, Clone, PartialEq)]
    pub struct Pin(u8);
    impl Pin {
        pub fn new(n: u8) -> Pin {
            Pin(n + 1)
        }
        pub fn id(&self) -> u8 {
            self.0
        }
    }

    #[derive(Debug)]
    pub struct Box {
        pub w: u32,
        pub h: u32,
    }
    impl Box {
        pub fn new(w: u32) -> Self {
            Box { w, h: w * 2 }
        }
        pub fn from(h: u32) -> Self {
            Box { w: h / 2, h }
        }
        pub fn leak(self) -> u32 {
            self.w * self.h
        }
        pub fn into_inner(b: Box) -> u32 {
            b.w
        }
    }

    #[derive(Debug)]
    pub struct AssertUnwindSafe(pub Vec<u8>);

    pub trait Neg {
        fn neg(&self) -> String;
    }
    impl Neg for Pin {
        fn neg(&self) -> String {
            format!("neg {}", self.0)
        }
    }
    impl std::ops::Neg for &Pin {
        type Output = i32;
        fn neg(self) -> i32 {
            -(self.0 as i32)
        }
    }
}

use hw::Pin;

fn all(pins: &[u8]) -> Vec<Pin> {
    pins.iter().copied().map(Pin::new).collect()
}

fn main() {
    let p = Pin::new(3);
    println!("{:?} {} {}", p, p.id(), hw::Pin::new(8).id());
    println!("{:?}", all(&[1, 2]));
    println!("{} {}", hw::Neg::neg(&p), -&p);
    let b = hw::Box::new(4);
    println!("{:?} {:?}", b, hw::Box::from(4));
    println!("{} {}", b.leak(), hw::Box::into_inner(hw::Box::new(7)));
    println!("{:?}", hw::AssertUnwindSafe(vec![1]).0.len());

    let c: Box<dyn Fn(u8) -> Pin> = Box::new(|n| Pin::new(n * 2));
    println!("{:?}", c(5));
    let d = std::boxed::Box::new(5);
    let e = std::pin::Pin::new(&d);
    println!("{} {}", d, **e);
    let f: std::pin::Pin<Box<i32>> = std::boxed::Box::pin(6);
    println!("{}", f);
}
