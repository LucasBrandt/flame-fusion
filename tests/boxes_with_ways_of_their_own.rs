// What a program says of its own `Box<Mine>` (Clone, Debug, PartialEq, Ord, Hash) holds for those Boxes only, and wherever they are.
#![allow(warnings)]
mod side_by_side {
    use std::collections::HashSet;
    use std::fmt;
    use std::hash::*;
    enum E {
        A(i32),
        B,
    }
    enum F {
        A,
    }
    impl Clone for Box<E> {
        fn clone(&self) -> Self {
            print!("E ");
            Box::new(E::B)
        }
    }
    impl Clone for Box<F> {
        fn clone(&self) -> Self {
            print!("F ");
            Box::new(F::A)
        }
    }
    impl fmt::Debug for Box<E> {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("boxed e")
        }
    }
    impl fmt::Debug for Box<F> {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("boxed f")
        }
    }
    impl fmt::Display for Box<E> {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("e")
        }
    }
    impl PartialEq for Box<E> {
        fn eq(&self, o: &Self) -> bool {
            print!("= ");
            true
        }
    }
    impl Eq for Box<E> {}
    impl PartialOrd for Box<E> {
        fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
            print!("< ");
            Some(std::cmp::Ordering::Less)
        }
    }
    impl Hash for Box<E> {
        fn hash<H: Hasher>(&self, h: &mut H) {
            print!("# ");
            1.hash(h)
        }
    }
    trait Tr {
        fn t(&self);
    }
    impl Tr for Box<E> {
        fn t(&self) {
            print!("tE ")
        }
    }
    impl Tr for Box<F> {
        fn t(&self) {
            print!("tF ")
        }
    }
    impl Tr for Box<Option<i32>> {
        fn t(&self) {
            print!("tO ")
        }
    }
    pub fn main() {
        let e = Box::new(E::A(1));
        let f = Box::new(F::A);
        let o = Box::new(Some(3));
        let n = Box::new(5);
        println!("{:?} {:?} {:?} {:?}", e.clone(), f.clone(), o.clone(), n.clone());
        println!("{e} {o:?} {n} {:?}", vec![e.clone()]);
        println!("{} {} {}", e == e.clone(), o == Box::new(None), n == Box::new(4));
        println!("{} {} {}", e < Box::new(E::B), o < Box::new(None), n < Box::new(4));
        println!("{:?}", o.cmp(&Box::new(None)));
        let mut s = HashSet::new();
        s.insert(Box::new(Some(1)));
        println!("{}", s.contains(&Box::new(Some(1))));
        e.t();
        f.t();
        o.t();
        let v: Vec<Box<dyn Tr>> = vec![Box::new(e), Box::new(f), Box::new(o)];
        for x in &v {
            x.t();
        }
        println!();
        let b = Box::new(Box::new(E::B));
        let mut c = b.clone();
        println!("{:?}", c);
        c.clone_from(&b);
        println!("{:?}", c);
    }
}

mod in_containers {
    use std::collections::*;
    use std::fmt;
    use std::hash::*;
    enum E {
        A(i32),
        B,
    }
    impl Clone for Box<E> {
        fn clone(&self) -> Self {
            print!("E ");
            Box::new(E::B)
        }
    }
    impl fmt::Debug for Box<E> {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("boxed e")
        }
    }
    impl PartialEq for Box<E> {
        fn eq(&self, o: &Self) -> bool {
            print!("= ");
            true
        }
    }
    impl Eq for Box<E> {}
    impl PartialOrd for Box<E> {
        fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(o))
        }
    }
    impl Ord for Box<E> {
        fn cmp(&self, o: &Self) -> std::cmp::Ordering {
            print!("< ");
            std::cmp::Ordering::Less
        }
    }
    impl Hash for Box<E> {
        fn hash<H: Hasher>(&self, h: &mut H) {
            print!("# ");
            1.hash(h)
        }
    }
    fn h<T: Hash>(t: &T) -> u64 {
        let mut h = DefaultHasher::new();
        t.hash(&mut h);
        h.finish()
    }
    pub fn main() {
        let e = vec![Box::new(E::A(1))];
        let o = vec![Box::new(Some(3))];
        let n = Some(Box::new(5));
        let p = vec![Box::new(Box::new(E::B))];
        println!("{:?} {:?} {:?} {:?}", e.clone(), o.clone(), n.clone(), p.clone());
        println!(
            "{} {} {} {}",
            e == e.clone(),
            o == vec![Box::new(None)],
            n == Some(Box::new(4)),
            o == o.clone()
        );
        println!(
            "{} {} {} {}",
            e < e.clone(),
            o < vec![Box::new(None)],
            n < Some(Box::new(4)),
            p == p.clone()
        );
        println!("{:?} {:?}", e.cmp(&vec![Box::new(E::B)]), o.cmp(&o));
        println!(
            "{} {} {}",
            h(&e) == h(&vec![Box::new(1)]),
            h(&o) == h(&vec![Some(3)]),
            h(&n) == h(&Some(5))
        );
        let b = Box::new(Box::new(E::B));
        let c = b.clone();
        println!("{c:?}");
        let mut m = BTreeSet::new();
        m.insert(Box::new(Some(2)));
        m.insert(Box::new(Some(1)));
        println!("{m:?}");
    }
}

mod hashes {
    use std::collections::*;
    use std::hash::*;
    enum E {
        A(i32),
        B,
    }
    struct S(i32);
    enum G {
        A(i32),
        B,
    }
    impl Hash for Box<E> {
        fn hash<H: Hasher>(&self, h: &mut H) {
            print!("# ");
            1.hash(h)
        }
    }
    impl Hash for Box<S> {
        fn hash<H: Hasher>(&self, h: &mut H) {
            print!("#s ");
            1.hash(h)
        }
    }
    impl Hash for G {
        fn hash<H: Hasher>(&self, h: &mut H) {
            print!("#g ");
            1.hash(h)
        }
    }
    #[derive(Hash)]
    struct D {
        a: Box<E>,
        b: Option<Box<S>>,
    }
    fn h<T: Hash>(t: &T) -> u64 {
        let mut h = DefaultHasher::new();
        t.hash(&mut h);
        h.finish()
    }
    pub fn main() {
        println!("{}", h(&Box::new(E::A(1))) == h(&1));
        println!("{}", h(&vec![Box::new(E::A(1))]) == h(&vec![Box::new(1)]));
        println!("{}", h(&vec![Box::new(S(1))]) == h(&vec![Box::new(1)]));
        println!("{}", h(&vec![G::B]) == h(&vec![Box::new(1)]));
        println!("{}", h(&vec![Box::new(G::B)]) == h(&vec![Box::new(1)]));
        println!("{}", h(&(Some(Box::new(S(1))), 1)) == h(&(Some(1), 1)));
        println!(
            "{}",
            h(&D {
                a: Box::new(E::B),
                b: Some(Box::new(S(1)))
            }) == h(&(1, Some(1)))
        );
    }
}

mod clone_from {
    use std::pin::Pin;
    pub fn main() {
        let p: Pin<Box<Option<i32>>> = Box::pin(Some(1));
        let mut q = Box::pin(None);
        q.clone_from(&p);
        println!("{q:?}");
        let b = Box::new(Some(1));
        let mut c = Box::new(None);
        c.clone_from(&b);
        println!("{c:?}");
        let b = Box::new(Box::new(Some(1)));
        let mut c = Box::new(Box::new(None));
        c.clone_from(&b);
        println!("{c:?}");
        let b = Box::new(Box::pin(Some(1)));
        let mut c = Box::new(Box::pin(None));
        c.clone_from(&b);
        println!("{c:?}");
        two();
    }
    #[derive(Debug)]
    enum E {
        A(i32),
    }
    impl Clone for Box<E> {
        fn clone(&self) -> Self {
            print!("E ");
            Box::new(E::A(9))
        }
    }
    pub fn two() {
        let mut a = Box::new(E::A(1));
        a.clone_from(&Box::new(E::A(2)));
        println!("{a:?}");
        let b = Box::new(E::A(3));
        a.clone_from(&b);
        {
            let r = &b;
            a.clone_from(r);
            let m = &mut a;
            m.clone_from(r);
            m.clone_from(&&b);
        }
        println!("{a:?}");
        let mut a = Box::new(Box::new(E::A(1)));
        a.clone_from(&Box::new(Box::new(E::A(2))));
        let b = Box::new(Box::new(E::A(2)));
        a.clone_from(&b);
        (*a).clone_from(&*b);
        (*a).clone_from(&b);
        println!("{a:?}");
        let mut v = vec![a];
        v[0].clone_from(&b);
        println!("{v:?}");
        let mut p = Box::pin(Box::new(E::A(1)));
        p.clone_from(&Box::pin(Box::new(E::A(1))));
        println!("{p:?}");
    }
}

mod clone_from_with_trait_objects_inside {
    use std::fmt::Debug;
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
    fn d(n: i32) -> D {
        Box::new(X(n))
    }
    pub fn main() {
        let mut x: Box<Option<D>> = Box::new(Some(d(1)));
        let y: Box<Option<D>> = Box::new(Some(d(2)));
        <Box<Option<D>> as Clone>::clone_from(&mut x, &y);
        println!("{x:?}");
        <Box<Option<D>>>::clone_from(&mut x, &y);
        println!("{x:?}");
        Clone::clone_from(&mut x, &y);
        println!("{x:?}");
        x.clone_from(&y);
        println!("{x:?}");
        {
            let r = &mut x;
            r.clone_from(&y);
            Clone::clone_from(r, &y);
        }
        println!("{x:?}");
        let a = <Box<Option<D>> as Clone>::clone(&y);
        let b = Clone::clone(&y);
        let c = y.clone();
        println!("{a:?} {b:?} {c:?}");
        let mut v = vec![x];
        v.clone_from(&vec![y]);
        println!("{v:?}");
    }
}

fn main() {
    side_by_side::main();
    in_containers::main();
    hashes::main();
    clone_from::main();
    clone_from_with_trait_objects_inside::main();
}
