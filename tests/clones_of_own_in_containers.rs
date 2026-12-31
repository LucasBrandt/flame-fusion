// A Clone of the program's, in what std clones, and in what is cloned into a place that has something already.
#![allow(warnings)]

mod iterators_and_cells {
    use std::{cell::*, collections::*, fmt::Debug, rc::Rc, sync::Arc};
    #[derive(Debug)]
    struct V(i32);
    impl Clone for V {
        fn clone(&self) -> V {
            print!("c{} ", self.0);
            V(self.0 + 100)
        }
    }
    trait Tr: Debug {
        fn dup(&self) -> D;
    }
    type D = Box<dyn Tr>;
    impl Tr for V {
        fn dup(&self) -> D {
            print!("d{} ", self.0);
            Box::new(V(self.0 + 1))
        }
    }
    impl Clone for D {
        fn clone(&self) -> D {
            self.dup()
        }
    }
    #[derive(Debug)]
    struct O<T>(Vec<T>);
    impl<T: Clone> Clone for O<T> {
        fn clone(&self) -> O<T> {
            print!("o ");
            O(self.0.iter().rev().cloned().collect())
        }
    }
    #[derive(Debug)]
    struct Q<T>(T);
    impl<T: Clone> Clone for Q<T> {
        fn clone(&self) -> Q<T> {
            print!("q ");
            Q(self.0.clone())
        }
    }
    fn d(n: i32) -> D {
        Box::new(V(n))
    }
    pub fn main() {
        let x = Some(d(1));
        println!("{:?}", x.iter().cloned().collect::<Vec<_>>());
        println!("{:?}", Some(&x).into_iter().cloned().collect::<Vec<_>>());
        println!("{:?}", Some(&d(2)).into_iter().cloned().collect::<Vec<_>>());
        println!("{:?}", Some(&RefCell::new(d(3))).into_iter().cloned().next());
        println!("{:?}", Some(&vec![d(4)]).into_iter().cloned().next());
        println!("{:?}", Some(&HashMap::from([(1, d(5))])).into_iter().cloned().next());
        println!("{:?}", O(vec![d(6)]).clone());
        println!("{:?}", O(vec![RefCell::new(d(7))]).clone());
        println!("{:?}", O(vec![Some(d(8))]).clone());
        println!("{:?}", Q(RefCell::new(d(9))).clone());
        println!("{:?}", Q(Cell::new(1)).clone());
        println!("{:?}", Q(vec![RefCell::new(d(10))]).clone());
        let it = vec![d(11)].into_iter().chain(Some(d(12)));
        println!("{:?}", it.clone().collect::<Vec<_>>());
        let it = it.skip(1);
        println!("{:?}", it.clone().collect::<Vec<_>>());
        println!("{:?}", it.clone().zip([1]).collect::<Vec<_>>());
        println!("{:?}", RefCell::new(d(13)).clone());
        println!(
            "{:?}",
            <RefCell<HashMap<i32, D>>>::clone(&RefCell::new(HashMap::from([(1, d(14))])))
        );
    }
}

mod ranges_and_rcs {
    use std::{cell::*, collections::*, fmt::Debug, iter, ops::*, rc::Rc, sync::Arc};
    #[derive(Debug)]
    struct V(i32);
    impl Clone for V {
        fn clone(&self) -> V {
            print!("c{} ", self.0);
            V(self.0 + 100)
        }
    }
    impl Drop for V {
        fn drop(&mut self) {
            print!("~{} ", self.0)
        }
    }
    trait Tr: Debug {
        fn dup(&self) -> D;
    }
    type D = Box<dyn Tr>;
    impl Tr for V {
        fn dup(&self) -> D {
            print!("d{} ", self.0);
            Box::new(V(self.0 + 1))
        }
    }
    impl Clone for D {
        fn clone(&self) -> D {
            self.dup()
        }
    }
    fn d(n: i32) -> D {
        Box::new(V(n))
    }
    pub fn main() {
        let it = vec![Bound::Included(d(1))].into_iter().chain(Some(Bound::Included(d(2))));
        println!("{:?}", it.clone().collect::<Vec<_>>());
        let it = vec![d(1)..d(2)].into_iter().chain(Some(d(3)..d(4)));
        println!("{:?}", it.clone().collect::<Vec<_>>());
        let it = vec![Bound::Included(d(1)..d(2))]
            .into_iter()
            .chain(Some(Bound::Included(d(3)..d(4))));
        println!("{:?}", it.clone().collect::<Vec<_>>());
        let x = Bound::Included(d(4));
        let it = iter::once(x)
            .chain(iter::repeat(Bound::Included(d(5))).take(1))
            .chain([Bound::Excluded(d(6))]);
        println!("{:?}", it.clone().collect::<Vec<_>>());
        let mut r: Rc<Arc<Option<D>>> = Arc::new(Some(d(7))).into();
        let q = r.clone();
        println!("{:?}", Rc::make_mut(&mut r));
        println!("{:?}", r);
        println!("{:?}", Rc::unwrap_or_clone(q));
        println!("-");
        let mut l = vec![d(8)..=d(9), d(10)..=d(11)];
        let it = l.drain(..1).collect::<Vec<_>>().into_iter();
        println!("{it:?}");
        println!("-");
        drop(it);
        println!("-");
        {
            let mut l = vec![V(8)..=V(9), V(10)..=V(11)];
            let it = l.drain(..1).collect::<Vec<_>>().into_iter();
            println!("{it:?}");
            let v: Vec<RangeInclusive<V>> = it.clone().collect();
            println!("{:?}", v);
            show(it);
            println!("-");
        }
        println!();
    }
    fn show<T: Debug>(x: T) {
        print!("{x:?} ");
    }
}

mod arcs {
    use std::{fmt::Debug, ops::ControlFlow, rc::Rc, sync::Arc};
    #[derive(Debug, Clone)]
    struct V(i32);
    impl Drop for V {
        fn drop(&mut self) {
            print!("~{} ", self.0)
        }
    }
    fn show<T: Debug>(x: T) {
        print!("{x:?} ");
    }
    pub fn main() {
        {
            let r: Arc<Arc<ControlFlow<V, i32>>> = Arc::new(ControlFlow::Break(V(1))).into();
            let q = r.clone();
            show(r);
            show(q);
        }
        println!("a");
        {
            let r: Arc<Arc<ControlFlow<V, i32>>> = Arc::new(Arc::new(ControlFlow::Break(V(1))));
            let q = r.clone();
            show(r);
            show(Arc::unwrap_or_clone(q));
        }
        println!("a");
        {
            let mut r: Arc<Arc<Option<V>>> = Arc::new(Some(V(1))).into();
            let q = r.clone();
            show(Arc::make_mut(&mut r));
            show(r);
            show(q);
        }
        println!("a");
        {
            let mut r: Arc<Arc<Option<V>>> = Arc::new(Some(V(1))).into();
            let q = r.clone();
            show(&q);
            show(Arc::make_mut(&mut r));
            show(r);
            print!("|");
            show(Arc::unwrap_or_clone(q));
        }
        println!("a");
    }
}

mod cloned_from {
    use std::collections::*;
    #[derive(Debug)]
    struct Z(i32);
    impl Clone for Box<Z> {
        fn clone(&self) -> Box<Z> {
            print!("z{} ", self.0);
            Box::new(Z(self.0 + 7))
        }
    }
    impl Drop for Z {
        fn drop(&mut self) {
            print!("~{} ", self.0)
        }
    }
    pub fn main() {
        let mut x = VecDeque::from([Box::new(Z(1)), Box::new(Z(2))]);
        let y = VecDeque::from([Box::new(Z(3)), Box::new(Z(4))]);
        x.clone_from(&y);
        println!("{x:?}");
        let mut x = Some(vec![Box::new(Z(5)), Box::new(Z(6))]);
        x.clone_from(&Some(vec![Box::new(Z(7)), Box::new(Z(8))]));
        println!("{x:?}");
    }
}

mod pins {
    use std::pin::Pin;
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
    fn from<T: Clone>(x: &mut T, y: &T) {
        x.clone_from(y)
    }
    pub fn main() {
        let mut x = Box::pin(W(1));
        let y = Box::pin(W(2));
        x.clone_from(&y);
        println!("{x:?}");
        from(&mut x, &y);
        println!("{x:?}");
        let mut x = Box::new(W(1));
        from(&mut x, &Box::new(W(3)));
        println!("{x:?}");
    }
}

mod boxes_in_boxes {
    #[derive(Debug)]
    struct Z(i32);
    impl Clone for Box<Z> {
        fn clone(&self) -> Box<Z> {
            print!("z{} ", self.0);
            Box::new(Z(self.0 + 7))
        }
    }
    pub fn main() {
        let a: Box<Box<Z>> = Box::new(Box::new(Z(1)));
        let r = &a;
        println!("{:?}", r.clone());
        let b = &a;
        let c: Box<Box<Z>> = b.clone();
        println!("{:?}", c);
        let d: Box<Z> = b.as_ref().clone();
        println!("{d:?}");
    }
}

mod makes_mut {
    use std::{pin::Pin, rc::Rc};
    #[derive(Debug)]
    struct V(i32);
    impl Clone for V {
        fn clone(&self) -> V {
            print!("v{} ", self.0);
            V(self.0 + 1)
        }
    }
    #[derive(Debug)]
    struct O<T>(T);
    impl<T: Clone> Clone for O<T> {
        fn clone(&self) -> O<T> {
            print!("o ");
            O(self.0.clone())
        }
    }
    pub fn main() {
        let mut r: Rc<O<Pin<Box<V>>>> = Rc::new(O(Box::pin(V(4))));
        let q = r.clone();
        println!("{:?}", Rc::make_mut(&mut r));
        println!("{:?}", (*q).clone());
        println!(
            "{:?}",
            Rc::unwrap_or_clone({
                let z = q.clone();
                z
            })
        );
        println!("{:?}", vec![O(Box::pin(V(5)))].clone());
        let mut r: Rc<O<Box<V>>> = Rc::new(O(Box::new(V(4))));
        let q = r.clone();
        println!("{:?}", Rc::make_mut(&mut r));
    }
}

mod joined {
    use std::{pin::Pin, rc::Rc};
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
        let mut x: Pin<Box<Box<[V]>>> = Box::pin(vec![V(304), V(305)].into_boxed_slice());
        let y: Pin<Box<Box<[V]>>> = Box::pin(vec![V(308), V(309)].into_boxed_slice());
        Clone::clone_from(&mut x, &y);
        println!("{x:?} {y:?}");
        let a = vec![vec![V(1)].into_iter()];
        let e = vec![V(2)].into_iter();
        println!("{:?}", [&a[..], &a[..]].join(&e));
    }
}

mod rc_of_a_box {
    use std::rc::Rc;
    #[derive(Debug, Clone)]
    struct W {
        n: i32,
    }
    fn show<T: std::fmt::Debug>(x: T) {
        print!("{x:?} ");
    }
    pub fn main() {
        let mut r: Rc<Box<Result<W, i32>>> = Box::new(Ok(W { n: 65 })).into();
        show(Rc::make_mut(&mut r));
        show({
            let x: &Box<Result<W, i32>> = Rc::make_mut(&mut r);
            x
        });
        let q = r.clone();
        show(&q);
        show(Rc::make_mut(&mut r));
        show(r);
        show(Rc::unwrap_or_clone(q));
    }
}

mod filled {
    use std::cell::*;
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
        let mut l = vec![OnceCell::from(Box::new(V(1))), OnceCell::from(Box::new(V(2)))];
        let e = OnceCell::from(Box::new(V(3)));
        l.fill(e);
        show(&l);
        let mut l = vec![Box::new(V(1)), Box::new(V(2))];
        l.fill(Box::new(V(3)));
        show(l);
        let a = [vec![1, 2], vec![3]];
        show([&a[..], &a[..1]].join(&vec![9]));
        show([&a[..], &a[..1]].join(&a[..]));
        show([&a[..], &a[..1]].join(&a[1]));
        show([[1, 2], [3, 4]].join(&0));
        show([[1, 2], [3, 4]].join(&[7, 8][..]));
        show([vec!["a"], vec!["b"]].join(&"-"));
    }
}

mod pins_by_path {
    use std::pin::Pin;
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
    pub fn main() {
        let mut x = Box::pin(W(1));
        let y = Box::pin(W(2));
        Clone::clone_from(&mut x, &y);
        println!("{x:?}");
        <Pin<Box<W>>>::clone_from(&mut x, &y);
        println!("{x:?}");
        <Pin<Box<W>> as Clone>::clone_from(&mut x, &y);
        println!("{x:?}");
    }
}

fn main() {
    iterators_and_cells::main();
    ranges_and_rcs::main();
    arcs::main();
    cloned_from::main();
    pins::main();
    boxes_in_boxes::main();
    makes_mut::main();
    joined::main();
    rc_of_a_box::main();
    filled::main();
    pins_by_path::main();
}
