mod printed {
    use std::fmt;
    struct Dog(i32);
    impl fmt::Display for &Dog { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "dog {}", self.0) } }
    impl fmt::Debug for &Dog { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "D{}", self.0) } }
    impl fmt::LowerHex for &Dog { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "x{:x}", self.0) } }
    impl fmt::Binary for &mut Dog { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "b{:x}", self.0) } }
    #[derive(Debug)] struct L<'a> { d: &'a Dog }
    fn show<T: fmt::Display>(t: T) -> String { t.to_string() }
    pub fn main() {
        let (a, mut z) = (Dog(17), Dog(17));
        println!("{} {:?} {:x} {}", &a, &a, &a, show(&a));
        println!("{:?} {:?} {:?} {}", vec![&a], Some(&a), L { d: &a }, show(&&a));
        let o: Box<dyn fmt::Display + '_> = Box::new(&a);
        println!("{o} {}", (&a).to_string());

        println!("{:b}", &mut z);
    }
}

mod hashed {
    use std::collections::{HashMap, HashSet};
    use std::hash::{Hash, Hasher, DefaultHasher};
    #[derive(PartialEq, Eq, Debug)]
    struct Dog(i32, i32);
    impl Hash for &Dog { fn hash<H: Hasher>(&self, h: &mut H) { (self.0 / 100).hash(h); } }
    #[derive(PartialEq, Eq, Hash, Debug)] struct L<'a> { d: &'a Dog }
    fn of<T: Hash>(t: T) -> u64 { let mut h = DefaultHasher::new(); t.hash(&mut h); h.finish() }
    pub fn main() {
        let (a, b) = (Dog(1, 2), Dog(3, 4));
        println!("{} {}", of(&a) == of(&b), of(Some(&a)) == of(Some(&b)));
        println!("{} {}", of(L { d: &a }) == of(L { d: &b }), of([&a]) == of(vec![&b]));
        let s: HashSet<&Dog> = [&a, &b].into_iter().collect();
        println!("{}", s.len());
        let mut m = HashMap::new(); m.insert((&a, 1), 2);
        println!("{:?}", m.get(&(&a, 1)));
    }
}

fn main() {
    printed::main();
    hashed::main();
}
