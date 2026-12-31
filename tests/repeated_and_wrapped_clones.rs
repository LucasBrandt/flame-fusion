// Clones that panic in `iter::repeat`, what `clone_from` is for a ManuallyDrop and a Pin, clones of iterators in one, and what goes
// between lists that are joined: it stays what it is, also if it leads to a `&str`.
#![allow(warnings)]
mod panics_and_clone_from {
    use std::{cell::Cell, iter, mem::ManuallyDrop, panic::*};
    thread_local!(static N: Cell<i32> = Cell::new(0));
    #[derive(Debug)]
    struct V(i32);
    impl Clone for V {
        fn clone(&self) -> V {
            N.with(|n| {
                n.set(n.get() - 1);
                if n.get() == 0 {
                    panic!("P")
                }
            });
            print!("v{} ", self.0);
            V(self.0 + 1)
        }
        fn clone_from(&mut self, o: &V) {
            print!("f{} ", o.0);
            self.0 = o.0 + 2
        }
    }
    impl Drop for V {
        fn drop(&mut self) {
            print!("~{} ", self.0)
        }
    }
    fn t(at: i32, f: impl FnOnce()) {
        N.with(|n| n.set(at));
        println!("{}", catch_unwind(AssertUnwindSafe(f)).is_ok());
    }
    pub fn main() {
        set_hook(Box::new(|_| print!("P ")));
        for at in 0..4 {
            t(at, || {
                let l: Vec<V> = iter::repeat(V(1)).take(2).collect();
                print!("{l:?} ");
            });
            t(at, || {
                let l: Vec<V> = iter::repeat(V(2)).take(1).collect::<Vec<_>>();
                print!("{l:?} ");
            });
            t(at, || {
                let l: Vec<V> = iter::repeat_n(V(3), 3).collect();
                print!("{l:?} ");
            });
            t(at, || {
                for x in iter::repeat(V(4)).take(2) {
                    print!("{x:?} ");
                }
            });
            t(at, || {
                let mut i = iter::repeat(V(5));
                let a = i.next();
                let b = i.next();
                print!("{a:?} {b:?} ");
            });
            t(at, || {
                let l = vec![V(6); 3];
                print!("{l:?} ");
            });
            t(at, || {
                let v = vec![V(7)];
                let l: Vec<V> = v.iter().cycle().take(3).cloned().collect();
                print!("{l:?} ");
            });
            t(at, || {
                let l: Vec<V> = vec![V(8), V(9)].into_iter().cycle().take(3).collect();
                print!("{l:?} ");
            });
            t(at, || {
                let l: Vec<V> = iter::repeat(V(10)).zip(0..2).map(|x| x.0).collect();
                print!("{l:?} ");
            });
            t(at, || {
                iter::repeat(V(11)).take(2).for_each(drop);
            });
        }
        N.with(|n| n.set(1000));
        let mut a = ManuallyDrop::new(V(20));
        let b = ManuallyDrop::new(V(30));
        a.clone_from(&b);
        println!("{a:?}");
        let mut a = Box::new(ManuallyDrop::new(V(20)));
        let b = Box::new(ManuallyDrop::new(V(30)));
        a.clone_from(&b);
        println!("{a:?}");
        Clone::clone_from(&mut a, &b);
        println!("{a:?}");
        let mut a = vec![ManuallyDrop::new(V(20))];
        let b = vec![ManuallyDrop::new(V(30))];
        a.clone_from(&b);
        println!("{a:?}");
        let mut a = Some(ManuallyDrop::new(V(20)));
        let b = Some(ManuallyDrop::new(V(30)));
        a.clone_from(&b);
        println!("{a:?}");

        use std::{borrow::Cow, cell::*, cmp::Reverse, num::Wrapping, ops::Bound, pin::Pin, rc::Rc, task::Poll};
        let mut a = ManuallyDrop::new(V(20));
        let b = ManuallyDrop::new(V(30));
        Clone::clone_from(&mut a, &b);
        println!("{a:?}");
        ManuallyDrop::clone_from(&mut a, &b);
        println!("{a:?}");
        {
            let r = &mut a;
            r.clone_from(&b);
        }
        println!("{a:?}");
        (*a).clone_from(&b);
        println!("{a:?}");
        let mut a = Rc::new(V(20));
        let b = Rc::new(V(30));
        a.clone_from(&b);
        println!("{a:?}");
        Clone::clone_from(&mut a, &b);
        println!("{a:?}");
        let mut a = Wrapping(V(20));
        let b = Wrapping(V(30));
        a.clone_from(&b);
        println!("{a:?}");
        let mut a = Reverse(V(20));
        let b = Reverse(V(30));
        a.clone_from(&b);
        println!("{a:?}");
        let mut a = Bound::Included(V(20));
        let b = Bound::Included(V(30));
        a.clone_from(&b);
        println!("{a:?}");
        let mut a = Poll::Ready(V(20));
        let b = Poll::Ready(V(30));
        a.clone_from(&b);
        println!("{a:?}");
        let mut a = (V(20), 1);
        let b = (V(30), 2);
        a.clone_from(&b);
        println!("{a:?}");
        let mut a = V(20)..V(21);
        let b = V(30)..V(31);
        a.clone_from(&b);
        println!("{a:?}");
        let mut a = OnceCell::from(V(20));
        let b = OnceCell::from(V(30));
        a.clone_from(&b);
        println!("{a:?}");
        let mut a = Box::new((V(20), ManuallyDrop::new(V(21))));
        let b = Box::new((V(30), ManuallyDrop::new(V(31))));
        a.clone_from(&b);
        println!("{a:?}");
        a.1.clone_from(&b.1);
        println!("{a:?}");
        let mut a = RefCell::new(ManuallyDrop::new(V(20)));
        let b = RefCell::new(ManuallyDrop::new(V(30)));
        a.clone_from(&b);
        println!("{a:?}");
        a.borrow_mut().clone_from(&b.borrow());
        println!("{a:?}");

        let mut a = RefCell::new(Box::pin(V(20)));
        let b = RefCell::new(Box::pin(V(30)));
        a.borrow_mut().clone_from(&b.borrow());
        println!("{a:?}");
        let p = Box::pin(V(1));
        let q = Box::pin(V(2));
        let mut r = &p;
        r.clone_from(&&q);
        println!("{r:?} {p:?}");
        {
            let mut m = &mut r;
            m.clone_from(&&p);
        }
        println!("{r:?}");
        let p = ManuallyDrop::new(V(1));
        let q = ManuallyDrop::new(V(2));
        let mut r = &p;
        r.clone_from(&&q);
        println!("{r:?} {p:?}");
        {
            let mut m = &mut r;
            m.clone_from(&&p);
        }
        println!("{r:?}");
        let m = std::sync::Mutex::new(ManuallyDrop::new(V(20)));
        m.lock().unwrap().clone_from(&ManuallyDrop::new(V(4)));
        println!("{m:?}");
        let m = std::sync::Mutex::new(V(20));
        m.lock().unwrap().clone_from(&V(4));
        println!("{m:?}");
        let mut m = vec![ManuallyDrop::new(V(20))];
        for x in &mut m {
            x.clone_from(&ManuallyDrop::new(V(4)));
        }
        m[0].clone_from(&ManuallyDrop::new(V(5)));
        println!("{m:?}");
    }
}

mod pins_of_values {
    use std::{fmt::Debug, ops::Bound, pin::Pin};
    trait Tr: Debug {
        fn dup_(&self) -> Box<dyn Tr>;
    }
    #[derive(Debug)]
    struct X(i32);
    impl Tr for X {
        fn dup_(&self) -> Box<dyn Tr> {
            print!("x{} ", self.0);
            Box::new(X(self.0 + 1))
        }
    }
    type D = Box<dyn Tr>;
    impl Clone for Box<dyn Tr> {
        fn clone(&self) -> Self {
            (**self).dup_()
        }
    }
    pub fn main() {
        let x: Pin<Box<Option<D>>> = Box::pin(Some(Box::new(X(3)) as D));
        let a = x.clone();
        println!("{:?}", a);
        let x: Box<Option<D>> = Box::new(Some(Box::new(X(3)) as D));
        let b = x.clone();
        println!("{:?}", b);
        let x: Pin<Box<Option<i32>>> = Box::pin(Some(3));
        let c = x.clone();
        println!("{:?}", c);
        let x: Box<Option<i32>> = Box::new(Some(3));
        let c = x.clone();
        println!("{:?}", c);
        let x: Pin<Box<i32>> = Box::pin(3);
        println!("{:?}", x);
        let x: Pin<Box<i32>> = From::from(Box::new(3));
        println!("{:?}", x);
        let mut x: std::rc::Rc<Pin<Box<i32>>> = std::rc::Rc::from(Box::pin(4));
        println!("{:?}", x);
        let x = std::rc::Rc::get_mut(&mut x).unwrap();
        println!("{x:?}");
    }
}

mod pins_of_bounds {
    use std::{fmt::Debug, ops::Bound, pin::Pin};
    trait Tr: Debug {
        fn dup_(&self) -> Box<dyn Tr>;
    }
    #[derive(Debug)]
    struct X(i32);
    impl Tr for X {
        fn dup_(&self) -> Box<dyn Tr> {
            print!("x{} ", self.0);
            Box::new(X(self.0 + 1))
        }
    }
    type D = Box<dyn Tr>;
    impl Clone for Box<dyn Tr> {
        fn clone(&self) -> Self {
            (**self).dup_()
        }
    }
    pub fn main() {
        let x: Pin<Box<Bound<D>>> = Box::pin(Bound::Included(Box::new(X(3)) as D));
        println!("{:?}", (&x).clone());
        println!("{:?}", x.clone());
        let x: Pin<Box<Option<D>>> = Box::pin(Some(Box::new(X(3)) as D));
        println!("{:?}", (&x).clone());
        println!("{:?}", x.clone());
        let x: Box<Bound<D>> = Box::new(Bound::Included(Box::new(X(3)) as D));
        println!("{:?}", (&x).clone());
        println!("{:?}", x.clone());
        let x: Bound<D> = Bound::Included(Box::new(X(3)) as D);
        println!("{:?}", (&x).clone());
        println!("{:?}", x.clone());
    }
}

mod between_lists {
    use std::mem::ManuallyDrop;
    pub fn main() {
        let mut l: Vec<ManuallyDrop<String>> = vec![ManuallyDrop::new(String::from("a")), ManuallyDrop::new(String::from("b"))];
        let e = ManuallyDrop::new(String::from("c"));
        println!("{:?}", [&l[..1], &l[1..]].join(&e));
        let l = [[Box::new(1)], [Box::new(2)]];
        let e = Box::new(3);
        println!("{:?}", l.join(&e));
        let l = [[std::rc::Rc::new(1)], [std::rc::Rc::new(2)]];
        let e = std::rc::Rc::new(3);
        println!("{:?}", l.join(&e));
        let l = [vec![ManuallyDrop::new(1)], vec![ManuallyDrop::new(2)]];
        let e = ManuallyDrop::new(3);
        println!("{:?}", l.join(&e));
        let e = vec![ManuallyDrop::new(3)];
        println!("{:?}", l.join(&e[..]));
        let e = ManuallyDrop::new(vec![ManuallyDrop::new(3)]);
        println!("{:?}", l.join(&e[..]));
        println!("{:?}", l.join(&**e));
    }
}

mod texts_between_lists {
    use std::{borrow::Cow, mem::ManuallyDrop, rc::Rc};
    pub fn main() {
        let l: Vec<Vec<Cow<str>>> = vec![vec!["a".into()], vec![Cow::Owned("b".to_string())]];
        let e: Cow<str> = "c".into();
        println!("{:?}", l.join(&e));
        let e: Cow<str> = Cow::Owned("c".into());
        let j = l.join(&e);
        println!("{:?} {}", j, matches!(j[1], Cow::Owned(_)));
        let l = [
            [ManuallyDrop::new(Rc::new(String::from("x")))],
            [ManuallyDrop::new(Rc::new(String::from("y")))],
        ];
        let e = ManuallyDrop::new(Rc::new(String::from("z")));
        println!("{:?}", l.join(&e));
        let l = [[Rc::new(String::from("x"))], [Rc::new(String::from("y"))]];
        let e = Rc::new(String::from("z"));
        let j = l.join(&e);
        println!("{:?} {}", j, Rc::strong_count(&e));
    }
}

mod into_counted {
    use std::{pin::Pin, rc::Rc, sync::Arc};
    pub fn main() {
        let mut r: Arc<Pin<Box<i32>>> = Box::pin(359).into();
        let q = r.clone();
        println!("{:?}", {
            let x: &Pin<Box<i32>> = Arc::make_mut(&mut r);
            x
        });
        println!("{:?} {:?}", q, r);
        println!("{:?}", Arc::unwrap_or_clone(q));
        let mut r: Rc<Box<i32>> = Box::new(4).into();
        **Rc::make_mut(&mut r) = 5;
        println!("{r:?}");
        let mut r: Rc<Box<i32>> = Rc::new(Box::new(4));
        let x: &mut Box<i32> = Rc::make_mut(&mut r);
        **x = 5;
        *x = Box::new(**x + 1);
        println!("{r:?}");
        let r: Rc<i32> = Box::new(4).into();
        println!("{r:?}");
        let r: Rc<Pin<Box<i32>>> = Rc::new(Box::pin(359));
        println!("{r:?}");
    }
}

mod iterators_in_a_manually_drop {
    use std::mem::ManuallyDrop;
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
    pub fn main() {
        let it = vec![ManuallyDrop::new(vec![V(1), V(2)].into_iter())]
            .into_iter()
            .chain(Some(ManuallyDrop::new(vec![V(3)].into_iter())));
        for x in it.clone() {
            println!("{}", x.len());
        }
        println!("{}", it.clone().skip(1).count());
        let n = V(9).0;
        println!("{n}");
    }
}

mod clone_from_of_boxed_enums {
    use std::{cell::RefCell, pin::Pin};
    #[derive(Debug)]
    struct W(i32);
    impl Clone for W {
        fn clone(&self) -> W {
            print!("w{} ", self.0);
            W(self.0 + 1)
        }
        fn clone_from(&mut self, o: &W) {
            print!("f{} ", o.0);
            self.0 = o.0 + 2
        }
    }
    impl Drop for W {
        fn drop(&mut self) {
            print!("~{} ", self.0)
        }
    }
    pub fn main() {
        let mut x: Box<Result<W, i32>> = Box::new(Ok(W(1)));
        let y: Box<Result<W, i32>> = Box::new(Ok(W(2)));
        Clone::clone_from(&mut x, &y);
        println!("{x:?}");
        x.clone_from(&y);
        println!("{x:?}");
        {
            let r = &mut x;
            r.clone_from(&y);
            Clone::clone_from(r, &y);
            <Box<Result<W, i32>>>::clone_from(r, &y);
            (**r).clone_from(&*y);
        }
        println!("{x:?}");
        let mut x: Box<Option<W>> = Box::new(Some(W(1)));
        let y = Box::new(Some(W(2)));
        Clone::clone_from(&mut x, &y);
        println!("{x:?}");
        let mut l = vec![x];
        l.clone_from(&vec![y]);
        println!("{l:?}");
        Clone::clone_from(&mut l[0], &Box::new(None));
        println!("{l:?}");
        let mut x: Box<Option<Box<Option<W>>>> = Box::new(Some(Box::new(Some(W(1)))));
        let y = Box::new(Some(Box::new(Some(W(2)))));
        Clone::clone_from(&mut x, &y);
        println!("{x:?}");
        x.clone_from(&y);
        println!("{x:?}");
        let mut x: Pin<Box<Option<W>>> = Box::pin(Some(W(1)));
        let y = Box::pin(Some(W(2)));
        Clone::clone_from(&mut x, &y);
        println!("{x:?}");
        let mut x: RefCell<Box<Option<W>>> = RefCell::new(Box::new(Some(W(1))));
        let y = RefCell::new(Box::new(Some(W(2))));
        Clone::clone_from(&mut x, &y);
        println!("{x:?}");
        x.clone_from(&y);
        println!("{x:?}");
    }
}

mod own_clone_of_a_boxed_enum {
    use std::pin::Pin;
    #[derive(Debug)]
    enum E {
        A(i32),
        B,
    }
    impl Clone for Box<E> {
        fn clone(&self) -> Self {
            print!("E ");
            Box::new(match **self {
                E::A(n) => E::A(n + 1),
                E::B => E::A(0),
            })
        }
        fn clone_from(&mut self, o: &Self) {
            print!("F ");
            **self = E::B;
            let _ = o;
        }
    }
    #[derive(Clone, Debug)]
    struct S {
        a: Box<E>,
        b: Vec<Box<E>>,
    }
    pub fn main() {
        let x = Box::new(E::A(1));
        let mut y = x.clone();
        println!("{y:?}");
        y.clone_from(&x);
        println!("{y:?}");
        Clone::clone_from(&mut y, &x);
        println!("{y:?}");
        let p = Box::pin(E::A(1));
        println!("{:?} {:?} {:?}", p.clone(), (&p).clone(), Clone::clone(&p));
        let mut v = vec![x];
        let w = v.clone();
        println!("{w:?}");
        v.clone_from(&w);
        println!("{v:?}");
        let s = S { a: y, b: v };
        println!("{:?}", s.clone());
        let mut o = Some(Box::new(E::A(4)));
        o.clone_from(&Some(Box::new(E::B)));
        println!("{o:?}");
        let mut q = Box::pin(E::A(1));
        q.clone_from(&p);
        println!("{q:?}");
    }
}

fn main() {
    panics_and_clone_from::main();
    pins_of_values::main();
    pins_of_bounds::main();
    between_lists::main();
    texts_between_lists::main();
    into_counted::main();
    iterators_in_a_manually_drop::main();
    clone_from_of_boxed_enums::main();
    own_clone_of_a_boxed_enum::main();
}
