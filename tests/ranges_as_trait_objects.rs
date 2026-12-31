// Ranges, enums and structs behind a `dyn` of a trait that is above Iterator: each step is seen by all.
#![allow(warnings)]

mod both_ends {
    trait It: Iterator<Item = i32> + DoubleEndedIterator {}
    impl<T: Iterator<Item = i32> + DoubleEndedIterator> It for T {}
    pub fn main() {
        let mut b: Box<dyn It> = Box::new(0..5);
        println!("{:?}", b.next());
        println!("{:?}", b.rev().collect::<Vec<_>>());
        let mut b: Box<dyn DoubleEndedIterator<Item = i32>> = Box::new(0..5);
        println!("{:?}", b.next());
        println!("{:?}", b.rev().collect::<Vec<_>>());
    }
}

mod all_kinds {
    trait It: Iterator<Item = i32> + DoubleEndedIterator {
        fn two(&mut self) -> i32 {
            self.next().unwrap_or(0) + self.next().unwrap_or(0)
        }
        fn left(&self) -> usize {
            self.size_hint().0
        }
    }
    impl<T: Iterator<Item = i32> + DoubleEndedIterator> It for T {}
    trait By: Iterator<Item = u8> {
        fn name(&self) -> String;
        fn own(self: Box<Self>) -> usize;
    }
    impl By for std::ops::RangeFrom<u8> {
        fn name(&self) -> String {
            format!("from {}", self.start)
        }
        fn own(self: Box<Self>) -> usize {
            self.start as usize
        }
    }
    impl By for std::ops::RangeInclusive<u8> {
        fn name(&self) -> String {
            format!("{self:?}")
        }
        fn own(self: Box<Self>) -> usize {
            self.count()
        }
    }
    enum E {
        A(i32),
        B(i32),
        C,
    }
    impl Iterator for E {
        type Item = i32;
        fn next(&mut self) -> Option<i32> {
            let (x, y) = match self {
                E::A(n) => (*n, E::B(*n + 1)),
                E::B(n) => (*n, E::C),
                E::C => return None,
            };
            *self = y;
            Some(x)
        }
    }
    impl DoubleEndedIterator for E {
        fn next_back(&mut self) -> Option<i32> {
            *self = E::C;
            Some(-1)
        }
    }
    #[derive(Clone, Copy)]
    struct S(i32);
    impl Iterator for S {
        type Item = i32;
        fn next(&mut self) -> Option<i32> {
            self.0 += 1;
            if self.0 < 9 {
                Some(self.0)
            } else {
                None
            }
        }
    }
    impl DoubleEndedIterator for S {
        fn next_back(&mut self) -> Option<i32> {
            None
        }
    }
    fn f(i: &mut dyn It) -> i32 {
        i.next().unwrap_or(-9) * 10 + i.two()
    }
    fn g(i: &mut dyn Iterator<Item = i32>) -> Option<i32> {
        i.next()
    }
    fn h<T: It + ?Sized>(i: &mut T) -> usize {
        i.next_back();
        i.left()
    }
    pub fn main() {
        let l: Vec<Box<dyn It>> = vec![
            Box::new(0..9),
            Box::new(1..=6),
            Box::new(E::A(4)),
            Box::new(S(2)),
            Box::new(vec![7, 8, 9].into_iter()),
            Box::new((0..20).step_by(3)),
            Box::new((1..8).rev()),
        ];
        for mut b in l {
            print!("{:?} ", b.next());
            print!("{} ", f(&mut *b));
            print!("{} ", h(&mut *b));
            print!("{:?} ", (&mut b).by_ref().take(1).collect::<Vec<_>>());
            print!("{:?} ", b.nth(0));
            print!("{} ", b.two());
            println!("{:?}", b.collect::<Vec<_>>());
        }
        let mut r = 0..9;
        println!("{} {r:?}", f(&mut r));
        let mut r = 0..=5;
        println!("{} {r:?}", h(&mut r));
        {
            let d: &mut dyn It = &mut r;
            d.next();
            println!("{:?}", d.max());
        }
        println!("{r:?}");
        let mut e = E::A(1);
        println!("{} {:?}", f(&mut e), e.next());
        let mut b: Box<dyn By> = Box::new(253..);
        println!("{:?} {:?} {}", b.next(), b.next(), b.name());
        let mut b: Box<dyn By> = Box::new(254..=255);
        println!("{} {:?} {:?} {:?} {}", b.name(), b.next(), b.next(), b.next(), b.name());
        let mut b: Box<dyn By> = Box::new(4..=9);
        b.next();
        println!("{}", b.own());
        for x in Box::new(3..6) as Box<dyn It> {
            print!("{x} ");
        }
        let mut b: Box<dyn It> = Box::new(3..60);
        for x in &mut b {
            if x > 5 {
                break;
            }
        }
        for x in b.by_ref() {
            print!("{x} ");
            if x > 8 {
                break;
            }
        }
        println!("{:?} {:?}", b.next(), b.size_hint());
        std::panic::set_hook(Box::new(|_| ()));
        let mut b: Box<dyn By> = Box::new(254..);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            for x in &mut b {
                print!("{x} ");
            }
        }));
        println!("{}", r.is_ok());
    }
}

mod twice_borrowed {
    trait It: Iterator<Item = i32> + DoubleEndedIterator {}
    impl<T: Iterator<Item = i32> + DoubleEndedIterator> It for T {}
    fn h<T: It + ?Sized>(i: &mut T) {
        i.next_back();
    }
    pub fn main() {
        let l: Vec<Box<dyn It>> = vec![Box::new(1..=6), Box::new(vec![7, 8, 9].into_iter())];
        for mut b in l {
            b.next();
            println!("{:?}", (&mut b).by_ref().take(1).collect::<Vec<_>>());
            println!("{:?}", (&mut b).take(1).collect::<Vec<_>>());
            println!("{:?}", b.by_ref().take(1).collect::<Vec<_>>());
        }
    }
}

mod where_they_end {
    pub fn main() {
        let mut r = 1..=5;
        {
            let d: &mut dyn Iterator<Item = i32> = &mut r;
            println!("{:?}", d.max());
        }
        println!("{r:?} {}", r.is_empty());
        let mut r = 1..=5;
        {
            let d = &mut r;
            println!("{:?}", d.max());
        }
        println!("{r:?}");
        let mut r = 1..=5;
        {
            let d: &mut dyn Iterator<Item = i32> = &mut r;
            println!("{:?}", d.last());
        }
        println!("{r:?}");
        let mut r = 1..=5;
        {
            let d: &mut dyn Iterator<Item = i32> = &mut r;
            for _ in &mut *d {}
            println!("{:?}", d.next());
        }
        println!("{r:?}");
        let mut r = 1..=5;
        {
            let d: &mut dyn Iterator<Item = i32> = &mut r;
            println!("{:?}", d.count());
        }
        println!("{r:?}");
        let mut r = 1..=5;
        {
            let d: &mut dyn DoubleEndedIterator<Item = i32> = &mut r;
            println!("{:?}", d.rfold(0, |a, b| a + b));
        }
        println!("{r:?}");
        let mut r = 1..=5;
        {
            let d: &mut dyn DoubleEndedIterator<Item = i32> = &mut r;
        }
        println!("{r:?}");
        let mut r = 1..=5;
        r.by_ref().last();
        println!("{r:?}");
        let mut r = 1..=5;
        r.by_ref().for_each(drop);
        println!("{r:?}");
    }
}

fn main() {
    both_ends::main();
    all_kinds::main();
    twice_borrowed::main();
    where_they_end::main();
}
