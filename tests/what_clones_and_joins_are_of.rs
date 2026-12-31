// Lists joined with something of a type that the lists say, Pins that are cloned through a reference, and an Arc that becomes an Rc of one.
#![allow(warnings)]
mod pins {
    use std::pin::Pin;
    #[derive(Debug)]
    struct V(i32);
    impl Clone for V {
        fn clone(&self) -> V {
            print!("v{} ", self.0);
            V(self.0 + 1)
        }
    }
    impl Drop for V {
        fn drop(&mut self) {
            print!("~{} ", self.0)
        }
    }
    fn show<T: std::fmt::Debug>(x: T) {
        print!("{x:?} ");
    }
    pub fn main() {
        let x: Pin<Box<Box<[V]>>> = Box::pin(vec![V(1)].into_boxed_slice());
        show((&x).clone());
        show(x.clone());
        let r = &x;
        show(r.clone());
        let y = Box::pin(V(3));
        show((&y).clone());
        show(y);
        let y = Box::pin([V(4), V(5)]);
        show((&y).clone());
        let z: Pin<Box<[V]>> = Box::into_pin(vec![V(6)].into_boxed_slice());
        show((&z).clone());
        show(z.clone());
        let z: Pin<Box<Vec<V>>> = Box::pin(vec![V(7)]);
        show((&z).clone());
        show(z.clone());
        let z: Pin<Box<Box<Vec<V>>>> = Box::pin(Box::new(vec![V(8)]));
        show((&z).clone());
        show(z.clone());
        println!();
    }
}

mod joined {
    use std::borrow::Cow;
    #[derive(Debug)]
    struct V(i32);
    impl Clone for V {
        fn clone(&self) -> V {
            print!("v{} ", self.0);
            V(self.0 + 1)
        }
    }
    impl Drop for V {
        fn drop(&mut self) {
            print!("~{} ", self.0)
        }
    }
    fn show<T: std::fmt::Debug>(x: T) {
        print!("{x:?} ");
    }
    pub fn main() {
        {
            let mut l: Vec<Cow<'static, [V]>> = vec![Cow::Owned(vec![V(1)]), Cow::Owned(vec![V(2)])];
            let e = Cow::Owned(vec![V(3)]);
            show([&l[..1], &l[1..]].join(&e));
        }
        println!();
        {
            let l = vec![vec![V(1)], vec![V(2)]];
            let e = V(3);
            show(l.join(&e));
        }
        println!();
        {
            let l = vec![vec![V(1)], vec![V(2)]];
            let e = vec![V(3)];
            show(l.join(&e[..]));
            show([&l[..1], &l[1..]].join(&e));
        }
        println!();
        {
            let l = [[Some(V(1))], [Some(V(2))]];
            let e = Some(V(3));
            show(l.join(&e));
        }
        println!();
        {
            let l = [[Some(V(1))], [Some(V(2))]];
            show(l.join(&Some(V(3))));
        }
    }
}

mod arcs {
    use std::{collections::*, rc::Rc, sync::Arc};
    #[derive(Debug)]
    struct V(i32);
    impl Clone for V {
        fn clone(&self) -> V {
            print!("v{} ", self.0);
            V(self.0 + 1)
        }
    }
    pub fn main() {
        let mut r: Rc<Arc<std::vec::IntoIter<V>>> = Arc::new(vec![V(1)].into_iter()).into();
        let q = r.clone();
        println!("{:?} {}", Rc::make_mut(&mut r), Arc::strong_count(&q));
        let mut r: Rc<Arc<Vec<V>>> = Arc::new(vec![V(1)]).into();
        let q = r.clone();
        println!("{:?} {}", Rc::make_mut(&mut r), Arc::strong_count(&q));
        let mut r: Rc<Arc<std::collections::vec_deque::IntoIter<i32>>> = Arc::new(VecDeque::from([1]).into_iter()).into();
        let q = r.clone();
        println!("{:?} {}", Rc::make_mut(&mut r), Arc::strong_count(&q));
    }
}

mod lent_closures {
    struct D(i32);
    impl Drop for D {
        fn drop(&mut self) {
            print!("~{} ", self.0);
        }
    }
    fn go(f: &mut dyn FnMut(i32)) {
        f(1)
    }
    fn genr<F: FnMut(i32) + Clone>(f: &mut F) {
        let mut g = f.clone();
        g(5);
        *f = g;
        f(2)
    }
    pub fn main() {
        let d = D(1);
        let mut n = 0;
        go(&mut |x| {
            n += d.0;
        });
        println!("{n}");
        let e = std::rc::Rc::new(D(2));
        genr(&mut move |x| {
            print!("{} ", e.0 + x);
        });
        println!("{n}");
    }
}

fn main() {
    pins::main();
    joined::main();
    arcs::main();
    lent_closures::main();
}
