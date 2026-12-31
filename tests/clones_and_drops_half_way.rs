// Clones and closures of which only some come about, or that are dropped with what holds them.
#![allow(warnings)]

mod closures {
    use std::cell::Cell;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    thread_local! { static B: Cell<i32> = Cell::new(0); }
    #[derive(Debug)]
    struct V(i32);
    impl Drop for V {
        fn drop(&mut self) {
            print!("~{} ", self.0)
        }
    }
    impl Clone for V {
        fn clone(&self) -> V {
            print!("c{} ", self.0);
            B.set(B.get() - 1);
            if B.get() == 0 {
                panic!("x")
            }
            V(self.0 + 100)
        }
    }
    fn run(n: i32, f: impl Fn()) {
        for b in 0..n {
            B.set(b);
            let r = catch_unwind(AssertUnwindSafe(&f));
            println!("{}", r.is_ok());
        }
    }
    pub fn main() {
        std::panic::set_hook(Box::new(|_| ()));
        run(3, || {
            let x = V(1);
            let f = move || x.clone();
            let g = (f.clone(), f.clone()).0;
            print!("{:?} ", g());
        });
        run(3, || {
            let x = V(2);
            let g = (x.clone(), x.clone()).0;
            print!("{:?} ", g);
        });
        run(3, || {
            let x = V(3);
            let f = move || x.clone();
            let g = (f.clone(), f.clone());
            print!("{:?} ", g.1());
        });
        run(3, || {
            let x = V(4);
            let f = move || x.clone();
            let g = [f.clone(), f.clone()];
            print!("{:?} ", g[0]());
        });
        run(3, || {
            let x = V(5);
            let y = V(6);
            let f = move || (x.clone(), y.clone());
            let g = f.clone();
            print!("{:?} ", g());
        });
    }
}

mod calls {
    struct V(i32);
    impl Drop for V {
        fn drop(&mut self) {
            print!("~{} ", self.0)
        }
    }
    fn idx(n: usize) -> usize {
        if n > 5 {
            panic!("i")
        }
        n
    }
    fn two(f: impl Fn(), n: usize) {
        f();
        print!("{n} ")
    }
    pub fn main() {
        std::panic::set_hook(Box::new(|_| ()));
        for n in [0, 9] {
            let r = std::panic::catch_unwind(|| {
                let mut l: Vec<Box<dyn Fn()>> = vec![Box::new(|| ())];
                let v = V(1);
                let w = V(3);
                l[idx(n)] = Box::new(move || print!("{} ", v.0));
                l[0]();
                two(move || print!("{} ", w.0), idx(n));
                print!("e ");
            });
            println!("{}", r.is_ok());
        }
        let r = std::panic::catch_unwind(|| {
            let w = V(4);
            two(move || print!("{} ", w.0), idx(9));
        });
        println!("{}", r.is_ok());
    }
}

mod ranges {
    #[derive(Debug)]
    struct V(i32);
    impl Drop for V {
        fn drop(&mut self) {
            print!("~{} ", self.0)
        }
    }
    fn f0() {
        let mut l = vec![V(8)..=V(9), V(10)..=V(11)];
        l.push(V(12)..=V(13));
        let it = l.drain(..1).collect::<Vec<_>>().into_iter();
        show(it);
        println!("e");
    }
    fn f1() {
        let mut l = vec![V(8)..=V(9), V(10)..=V(11)];
        let it = l.drain(..1).collect::<Vec<_>>().into_iter();
        println!("{:?}", it);
        println!("e");
    }
    fn f2() {
        let l = vec![V(8)..=V(9), V(10)..=V(11)];
        let it = l.into_iter();
        println!("{:?}", it);
        println!("e");
    }
    fn f3() {
        let l = vec![V(8)..=V(9), V(10)..=V(11)];
        show(l.into_iter());
        println!("e");
    }
    fn show<T: std::fmt::Debug>(x: T) {
        print!("{x:?} ");
    }
    pub fn main() {
        f0();
        f1();
        f2();
        f3();
    }
}

mod slices_in_rcs {
    use std::rc::Rc;
    #[derive(Debug)]
    struct V(i32);
    impl Drop for V {
        fn drop(&mut self) {
            print!("~{} ", self.0)
        }
    }
    fn show<T: std::fmt::Debug>(x: T) {
        print!("{x:?} ");
    }
    pub fn main() {
        let l = vec![V(1), V(2)];
        show(l.into_iter().map(|x| x).collect::<Rc<[_]>>());
        show([V(3)].into_iter().collect::<Box<[_]>>());
        let r: Rc<[_]> = [V(5)].into_iter().collect();
        println!("{r:?}");
        show(Rc::<[_]>::from(vec![V(6)]));
        show(vec![V(7)].into_iter().map(Some).collect::<Option<Rc<[_]>>>());
    }
}

fn main() {
    closures::main();
    calls::main();
    ranges::main();
    slices_in_rcs::main();
}
