mod oddly {
    use std::cell::{Cell, RefCell};
    use std::cmp::{max, min, Ordering, Reverse};
    use std::collections::*;
    use std::rc::Rc;
    #[derive(Debug)]
    struct Dog { age: f64, asked: Cell<u32> }
    impl Dog { fn new(age: f64) -> Dog { Dog { age, asked: Cell::new(0) } } }
    impl PartialEq for &Dog {
        fn eq(&self, o: &&Dog) -> bool { print!("<eq {} {}>", self.age, o.age); self.asked.set(self.asked.get() + 1); self.age == o.age }
        fn ne(&self, o: &&Dog) -> bool { print!("<ne>"); self.age != o.age }
    }
    impl PartialOrd for &Dog {
        fn partial_cmp(&self, o: &&Dog) -> Option<Ordering> { print!("<cmp>"); self.age.partial_cmp(&o.age) }
        fn lt(&self, o: &&Dog) -> bool { print!("<lt>"); self.age < o.age }
    }
    impl PartialEq<Dog> for &Dog { fn eq(&self, o: &Dog) -> bool { print!("<val>"); self.age == o.age } }
    impl PartialEq<&mut Dog> for &Dog { fn eq(&self, o: &&mut Dog) -> bool { print!("<mut>"); self.age == o.age } }

    struct Id(u8);
    impl PartialEq for &Id { fn eq(&self, o: &Self) -> bool { std::ptr::eq(*self, *o) } }
    impl Eq for &Id {}
    #[derive(PartialEq, Debug)] struct P<T>(T);
    #[derive(PartialEq, PartialOrd, Debug)] enum Tree<'a> { Leaf(&'a Dog), Node(Vec<Tree<'a>>) }

    struct Num(i32);
    impl PartialEq for &Num { fn eq(&self, o: &Self) -> bool { self.0 == o.0 } }
    impl Eq for &Num {}
    impl PartialOrd for &Num { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }
    impl Ord for &Num {
        fn cmp(&self, o: &Self) -> Ordering { o.0.cmp(&self.0) }
        fn max(self, o: Self) -> Self { print!("<max>"); if self.0 > o.0 { self } else { o } }
    }
    fn by_ref<T>(a: &T, b: &T) -> bool where for<'a> &'a T: PartialEq { a == b }
    fn by_ref_ord<T>(a: &T, b: &T) -> Ordering where for<'a> &'a T: Ord { a.cmp(&b) }
    fn all_same<'a, T>(l: &'a [T]) -> bool where &'a T: PartialEq { l.windows(2).all(|w| &w[0] == &w[1]) }

    pub fn main() {
        let (a, b, c, n) = (Dog::new(1.0), Dog::new(1.0), Dog::new(2.0), Dog::new(f64::NAN));
        println!("{} {}", &a == &b, &a != &b);
        println!("{} {}", &n == &n, Some(&n) == Some(&n));
        println!("{} {}", [&n] == [&n], vec![&n] != vec![&n]);
        println!("{} {}", (&a, 1) == (&b, 1), (&a, 1) != (&c, 1));
        println!("{} {}", P(&a) == P(&b), P(&a) != P(&c));
        println!("{} {}", Some(&a) != Some(&b), Ok::<&Dog, ()>(&a) == Ok(&c));
        println!("{} {}", &a < &c, Some(&a) < Some(&c));
        println!("{} {}", &a <= &c, (&a, 1) >= (&b, 2));
        println!("{}", vec![&a, &b] == [Dog::new(1.0), Dog::new(1.0)]);
        let mut m = Dog::new(1.0);
        println!("{}", &a == &mut m);
        println!("{} {}", [&a, &b].contains(&&c), [&n].contains(&&n));
        println!("{}", Rc::new(&a) == Rc::new(&b));
        println!("{} {}", Box::new(&a) == Box::new(&b), RefCell::new(&a) == RefCell::new(&b));
        println!("{}", VecDeque::from([&a]) == VecDeque::from([&b]));
        println!("{}", HashMap::from([(1, &a)]) == HashMap::from([(1, &c)]));
        println!("{}", BTreeMap::from([(1, &a)]) == BTreeMap::from([(1, &b)]));
        println!("{}", [&a, &c].iter().eq([&b, &c].iter()));
        println!("{}", [&a, &c].starts_with(&[&b]));
        println!("{}", Tree::Node(vec![Tree::Leaf(&a)]) == Tree::Node(vec![Tree::Leaf(&b)]));
        println!("{:?}", Tree::Node(vec![Tree::Leaf(&a)]).partial_cmp(&Tree::Node(vec![Tree::Leaf(&c)])));
        let mut v = vec![&a, &b, &c]; v.dedup(); println!("{}", v.len());
        v.retain(|x| x != &&c); println!("{}", v.len());
        println!("{} {}", by_ref(&a, &b), all_same(&[Dog::new(3.0), Dog::new(3.0)]));
        assert_eq!(&a, &b); assert_ne!(&a, &c); assert_eq!(Some(&a), Some(&b)); println!();
        println!("{} {}", (&&a).eq(&&b), (&a).eq(&&b));
        println!("{}", a.asked.get());

        let (i, j) = (Id(1), Id(1));
        println!("{} {} {}", &i == &i, &i == &j, Some(&i) == Some(&i));
        println!("{} {}", vec![&i, &j].contains(&&j), [&i, &j] == [&j, &i]);
        println!("{:?} {}", [&i, &j].iter().position(|x| *x == &j), i.0 + j.0);

        let (x, y, z) = (Num(1), Num(2), Num(3));
        println!("{} {}", max(&x, &y).0, min(&x, &y).0);
        println!("{} {:?}", (&x).max(&y).0, by_ref_ord(&x, &y));
        println!("{:?}", Reverse(&x).cmp(&Reverse(&y)));
        println!("{}", [&x, &z, &y].into_iter().max().unwrap().0);
        let mut v = vec![&x, &z, &y];
        v.sort_by_key(|n| Reverse(*n)); println!("{:?}", v.iter().map(|n| n.0).collect::<Vec<_>>());
        v.sort_unstable(); println!("{:?} {}", v.iter().map(|n| n.0).collect::<Vec<_>>(), v.is_sorted());
        println!("{:?} {:?}", v.binary_search(&&x), v.binary_search(&&Num(9)));
        let mut h = BinaryHeap::from(v); println!("{} {}", h.pop().unwrap().0, h.peek().unwrap().0);
        println!("{:?} {}", Some(&x).max(None).map(|n| n.0), (&x, 'a').max((&y, 'b')).1);
        println!("{:?} {:?}", [&x, &y].cmp(&[&x, &z]), vec![&x] > vec![&y]);
        println!("{}", (&y).clamp(&z, &x).0);
    }
}

mod generic {
    use std::cmp::Ordering;
    use std::collections::*;
    use std::hash::{Hash, Hasher};
    trait Kind { const K: i32; fn key(&self) -> i32; }
    struct W<T> { v: T, tag: &'static str }
    impl<'a, T: Kind> PartialEq for &'a W<T> { fn eq(&self, o: &Self) -> bool { self.v.key() + T::K == o.v.key() + T::K } }
    impl<'a, T: Kind> Eq for &'a W<T> {}
    impl<'a, T: Kind> PartialOrd for &'a W<T> { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { self.v.key().partial_cmp(&o.v.key()).map(Ordering::reverse) } }
    impl<'a, T: Kind> Ord for &'a W<T> { fn cmp(&self, o: &Self) -> Ordering { self.partial_cmp(o).unwrap() } }
    impl<'a, T: Kind> Hash for &'a W<T> { fn hash<H: Hasher>(&self, h: &mut H) { self.v.key().hash(h) } }
    impl Kind for i32 { const K: i32 = 1; fn key(&self) -> i32 { self % 10 } }
    impl Kind for String { const K: i32 = 2; fn key(&self) -> i32 { self.len() as i32 } }
    struct S { n: i32 }
    impl PartialEq for &mut S { fn eq(&self, o: &Self) -> bool { self.n == o.n } }
    impl PartialEq<i32> for &mut S { fn eq(&self, o: &i32) -> bool { self.n == *o } }
    type R<'a> = &'a Via; struct Via(u8);
    impl PartialEq for R<'_> { fn eq(&self, o: &Self) -> bool { self.0 / 2 == o.0 / 2 } }
    struct Dd(u8);
    impl PartialEq for &&Dd { fn eq(&self, o: &Self) -> bool { self.0 / 2 == o.0 / 2 } }
    struct Seen<'a, T: Kind> { all: HashSet<&'a W<T>>, order: BTreeMap<&'a W<T>, usize> }
    impl<'a, T: Kind> Seen<'a, T> {
        fn add(&mut self, w: &'a W<T>) -> bool { let n = self.order.len(); self.order.entry(w).or_insert(n); self.all.insert(w) }
    }
    #[derive(PartialEq, Eq, Hash, PartialOrd, Ord)]
    struct Pair<A, B>(A, B);
    fn uniq<T: PartialEq + Copy>(l: &[T]) -> usize { let mut out: Vec<T> = Vec::new(); for x in l { if !out.contains(x) { out.push(*x); } } out.len() }
    fn inner() -> bool {
        struct In(i32);
        impl PartialEq for &In { fn eq(&self, o: &&In) -> bool { self.0 == -o.0 } }
        impl PartialEq<In> for &In { fn eq(&self, o: &In) -> bool { self.0 == o.0 } }
        &In(1) == &In(-1) && &In(1) == In(1) && Some(&In(1)) != Some(&In(1))
    }
    pub fn main() {
        let l = [W { v: 1, tag: "a" }, W { v: 11, tag: "b" }, W { v: 2, tag: "c" }];
        let t = [W { v: "xy".to_string(), tag: "s" }, W { v: "zz".to_string(), tag: "t" }];
        let mut s = Seen { all: HashSet::new(), order: BTreeMap::new() };
        println!("{:?}", l.iter().map(|w| s.add(w)).collect::<Vec<_>>());
        println!("{:?}", s.order.iter().map(|(w, n)| (w.tag, *n)).collect::<Vec<_>>());
        println!("{} {}", uniq(&[&l[0], &l[1], &l[2]]), uniq(&[&t[0], &t[1]]));
        println!("{} {}", Pair(&l[0], 1) == Pair(&l[1], 1), Pair(&l[0], &t[0]) == Pair(&l[1], &t[1]));
        println!("{:?} {}", Pair(&l[0], 1).cmp(&Pair(&l[2], 0)), Pair(&t[0], 1) < Pair(&t[1], 2));
        let m: HashMap<Pair<&W<i32>, bool>, &str> = l.iter().map(|w| (Pair(w, true), w.tag)).collect();
        println!("{} {}", m.len(), m[&Pair(&l[0], true)]);
        let (mut a, mut b) = (S { n: 1 }, S { n: 1 });
        println!("{} {}", &mut a == &mut b, Some(&mut a) == Some(&mut b));
        println!("{} {}", &mut a == 1, vec![&mut a] == [1]);
        b.n = 2; println!("{}", [&mut a] == [&mut b]);
        println!("{} {}", [&Via(2)] == [&Via(3)], [&Via(1)].contains(&&Via(2)));
        println!("{} {}", &&Dd(2) == &&Dd(3), Some(&&Dd(1)) == Some(&&Dd(2)));
        println!("{}", inner());
        let r: Result<&Via, &W<i32>> = Err(&l[0]);
        println!("{}", r == Err(&l[1]));
        match Some(&l[0]) { x if x == Some(&l[1]) => println!("same"), _ => println!("other") }
    }
}

fn main() {
    oddly::main();
    generic::main();
}
