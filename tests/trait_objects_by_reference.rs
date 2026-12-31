mod by_reference {
    use std::fmt::{self, *}; use std::cmp::Ordering; use std::hash::*; use std::collections::*;
    trait Shape { fn n(&self) -> i32; }
    impl Shape for i32 { fn n(&self) -> i32 { *self } }
    struct Q(i32); impl Shape for Q { fn n(&self) -> i32 { self.0 } }
    enum E { X, Y } impl Shape for E { fn n(&self) -> i32 { match self { E::X => 1, E::Y => 2 } } }
    impl PartialEq for &dyn Shape { fn eq(&self, o: &Self) -> bool { self.n() == o.n() } }
    impl Eq for &dyn Shape {}
    impl PartialOrd for &dyn Shape { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }
    impl Ord for &dyn Shape { fn cmp(&self, o: &Self) -> Ordering { o.n().cmp(&self.n()) } }
    impl Hash for &dyn Shape { fn hash<H: Hasher>(&self, h: &mut H) { self.n().hash(h) } }
    impl Debug for &dyn Shape { fn fmt(&self, f: &mut Formatter) -> fmt::Result { write!(f, "Ref{}", self.n()) } }
    impl Display for &dyn Shape { fn fmt(&self, f: &mut Formatter) -> fmt::Result { write!(f, "ref {}", self.n()) } }
    #[derive(PartialEq, Eq, PartialOrd, Ord, Hash, Debug)] struct H<'a> { s: &'a dyn Shape }
    pub fn main() {
        let (a, b, c, d): (&dyn Shape, &dyn Shape, &dyn Shape, &dyn Shape) = (&1, &Q(1), &Q(2), &E::X);
        println!("{} {} {}", a == b, a == c, a == d);
        println!("{} {}", Some(a) == Some(b), vec![a, c] == vec![b, d]);
        println!("{} {}", [a, b].contains(&d), H { s: a } == H { s: d });
        println!("{} {} {}", a < c, Some(a) < Some(c), H { s: a } < H { s: c });
        let mut v = vec![a, b, c, d]; v.sort(); println!("{:?}", v); v.dedup(); println!("{:?} {}", v, v[0]);
        println!("{}", v.iter().max().unwrap());
        let s: HashSet<&dyn Shape> = [a, b, c, d].into_iter().collect(); println!("{}", s.len());
        let s: HashSet<H> = [a, b, c, d].into_iter().map(|s| H { s }).collect(); println!("{}", s.len());
        let s: BTreeSet<&dyn Shape> = [a, b, c, d].into_iter().collect(); println!("{:?}", s);
    }
}

mod themselves {
    use std::cmp::Ordering; use std::hash::*; use std::collections::*; use std::fmt::*;
    trait Shape { fn n(&self) -> i32; }
    impl Shape for i32 { fn n(&self) -> i32 { *self } }
    struct Q(i32); impl Shape for Q { fn n(&self) -> i32 { self.0 } }
    impl PartialEq for dyn Shape { fn eq(&self, o: &Self) -> bool { self.n() == o.n() } }
    impl Eq for dyn Shape {}
    impl PartialOrd for dyn Shape { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }
    impl Ord for dyn Shape { fn cmp(&self, o: &Self) -> Ordering { o.n().cmp(&self.n()) } }
    impl Hash for dyn Shape { fn hash<H: Hasher>(&self, h: &mut H) { self.n().hash(h) } }
    type B = Box<dyn Shape>;
    fn all() -> Vec<B> { vec![Box::new(1), Box::new(Q(1)), Box::new(Q(2)), Box::new(1)] }
    fn p<'a>(l: impl IntoIterator<Item = &'a B>) { println!("{:?}", l.into_iter().map(|b| b.n()).collect::<Vec<_>>()); }
    pub fn main() {
        let s: HashSet<B> = all().into_iter().collect(); println!("{} {}", s.len(), s.contains(&(Box::new(Q(2)) as B)));
        let s: BTreeSet<B> = all().into_iter().collect(); p(&s);
        let mut v = all(); v.sort(); p(&v); v.dedup(); p(&v);
        p(v.iter().max()); println!("{}", Some(&v[0]) < Some(&v[1]));
        let mut m = HashMap::new(); for b in all() { *m.entry((b, 1)).or_insert(0) += 1; } println!("{}", m.len());
    }
}

mod in_a_box {
    use std::fmt::{self, *};
    trait Shape { fn n(&self) -> i32; }
    impl Shape for i32 { fn n(&self) -> i32 { *self } }
    struct Q(i32); impl Shape for Q { fn n(&self) -> i32 { self.0 } }
    impl Debug for Box<dyn Shape> { fn fmt(&self, f: &mut Formatter) -> fmt::Result { write!(f, "Box{}", self.n()) } }
    impl Display for Box<dyn Shape> { fn fmt(&self, f: &mut Formatter) -> fmt::Result { write!(f, "box {}", self.n()) } }
    #[derive(Debug)] struct L { b: Box<dyn Shape> }
    pub fn main() {
        let b: Box<dyn Shape> = Box::new(Q(3));
        println!("{:?} {}", b, b);
        println!("{:?} {:?}", Some(&b), &b);
        println!("{} {:?}", b.to_string(), L { b });
        println!("{:?}", vec![Box::new(1) as Box<dyn Shape>]);
    }
}

mod one_value {
    trait Shape { fn n(&self) -> i32; }
    impl Shape for i32 { fn n(&self) -> i32 { *self } }
    struct Q(i32); impl Shape for Q { fn n(&self) -> i32 { self.0 } }
    impl PartialEq for &dyn Shape { fn eq(&self, o: &Self) -> bool { self.n() == o.n() } }
    pub fn main() {
        let (a, b, c): (&dyn Shape, &dyn Shape, &dyn Shape) = (&1, &Q(1), &Q(2));
        println!("{} {}", a == b, a == c);
        println!("{} {}", Some(a) == Some(b), vec![a, c] == vec![b, a]);
        println!("{}", [a, b].contains(&b));
    }
}

fn main() {
    by_reference::main();
    themselves::main();
    in_a_box::main();
    one_value::main();
}
