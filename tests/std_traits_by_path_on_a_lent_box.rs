// Methods of std's traits on a `&mut Box<dyn Tr>`, by their path and through generic functions.
#![allow(warnings)]

mod boxes_in_boxes {
    use std::fmt::Debug;
    use std::io::*;
    trait Rs: Read + Seek {}
    impl<T: Read + Seek> Rs for T {}
    trait N {
        fn n(&self) -> i32;
    }
    trait M: N + Debug {
        fn m(&mut self) -> i32 {
            self.n() + 100
        }
    }
    #[derive(Debug)]
    struct A(i32);
    impl N for A {
        fn n(&self) -> i32 {
            self.0
        }
    }
    impl<T: N + ?Sized> N for Box<T> {
        fn n(&self) -> i32 {
            (**self).n() + 1
        }
    }
    impl<T: N + Debug> M for T {}
    trait It: Iterator<Item = i32> + DoubleEndedIterator {}
    impl<T: Iterator<Item = i32> + DoubleEndedIterator> It for T {}
    pub fn main() {
        let a: Box<dyn Rs> = Box::new(Cursor::new(vec![1u8, 2, 3]));
        let mut b: Box<dyn Rs> = Box::new(a);
        let mut l = [0; 2];
        println!("{:?} {:?}", b.read(&mut l), l);
        println!("{:?}", b.seek(SeekFrom::Current(-1)));
        let r = &mut b;
        let mut v = vec![];
        println!("{:?} {:?}", r.read_to_end(&mut v), v);
        let a: Box<dyn M> = Box::new(A(3));
        println!("{}", a.n());
        let mut b: Box<dyn M> = Box::new(a);
        println!("{} {} {b:?}", (*b).n(), b.m());
        let a: Box<dyn It> = Box::new(0..5);
        let mut b: Box<dyn It> = Box::new(a);
        println!("{:?} {:?} {:?}", b.next(), b.next_back(), (&mut b).rev().last());
    }
}

mod by_path {
    use std::hash::*;
    use std::io::*;
    struct H1(u64);
    impl Hasher for H1 {
        fn finish(&self) -> u64 {
            self.0
        }
        fn write(&mut self, b: &[u8]) {
            print!("h{b:?} ");
            self.0 += 1
        }
    }
    struct K(u64);
    impl Seek for K {
        fn seek(&mut self, p: SeekFrom) -> Result<u64> {
            print!("{p:?} ");
            self.0 += 1;
            Ok(self.0)
        }
    }
    impl Read for K {
        fn read(&mut self, b: &mut [u8]) -> Result<usize> {
            print!("r{} ", b.len());
            self.0 += 1;
            b[0] = 7;
            Ok(1)
        }
    }
    trait T {
        fn a(&self) -> i32;
        fn b(&mut self) -> i32;
    }
    impl T for K {
        fn a(&self) -> i32 {
            1
        }
        fn b(&mut self) -> i32 {
            self.0 += 1;
            self.0 as i32
        }
    }
    impl<X: T + ?Sized> T for Box<X> {
        fn a(&self) -> i32 {
            (**self).a() + 10
        }
        fn b(&mut self) -> i32 {
            (**self).b() + 10
        }
    }
    fn hx<H: Hasher>(h: &mut H) {
        h.write_i32(5);
        println!("{}", h.finish());
    }
    pub fn main() {
        let mut h: Box<dyn Hasher> = Box::new(H1(1));
        let r = &mut h;
        <Box<dyn Hasher> as Hasher>::write_u8(r, 9);
        Hasher::write_i32(r, 9);
        <dyn Hasher>::write_u8(&mut **r, 3);
        println!("{}", Hasher::finish(r));
        hx(r);
        hx(&mut *r);
        *r = Box::new(H1(7));
        Hasher::write(r, &[1]);
        let mut k: Box<dyn Seek> = Box::new(K(1));
        let r = &mut k;
        println!("{:?}", Seek::seek(r, SeekFrom::Start(2)).unwrap());
        println!("{:?}", <Box<dyn Seek>>::seek(r, SeekFrom::Start(2)).unwrap());
        let mut k: Box<dyn Read> = Box::new(K(1));
        let r = &mut k;
        println!("{:?}", Read::read(r, &mut [0; 3]).unwrap());
        println!("{:?}", <Box<dyn Read> as Read>::read(r, &mut [0; 3]).unwrap());
        println!("{:?}", <Box<dyn Read>>::read_exact(r, &mut [0; 3]).unwrap());
        let mut k: Box<dyn T> = Box::new(K(1));
        let r = &mut k;
        println!("{} {} {} {}", T::a(r), T::b(r), <Box<dyn T>>::b(r), <dyn T>::b(&mut **r));
    }
}

mod hashers {
    use std::hash::*;
    struct H1(u64);
    impl Hasher for H1 {
        fn finish(&self) -> u64 {
            print!("fin ");
            self.0
        }
        fn write(&mut self, b: &[u8]) {
            print!("h{b:?} ");
            self.0 += 1
        }
    }
    fn hx<H: Hasher>(mut h: H) {
        h.write_i32(5);
        7u8.hash(&mut h);
        println!("{}", h.finish());
    }
    fn hd(h: &mut dyn Hasher) {
        hx(&mut *h);
        hx(h);
    }
    pub fn main() {
        let mut h: Box<dyn Hasher> = Box::new(H1(1));
        hx(&mut h);
        let r = &mut h;
        hx(&mut *r);
        hx(&mut &mut *r);
        hx(&mut **r);
        hx(&mut &mut **r);
        hx(r);
        hd(&mut h);
        hd(&mut *h);
        hx(H1(8));
        hx(h);
        hx(&mut H1(6));
        hx(&mut &mut H1(7));
        hx(&mut DefaultHasher::new());
        hx(DefaultHasher::new());
    }
}

fn main() {
    boxes_in_boxes::main();
    by_path::main();
    hashers::main();
}
