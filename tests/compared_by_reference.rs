mod everywhere {
    use std::cmp::Ordering;
    use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
    use std::hash::{Hash, Hasher};

    struct Dog {
        age: i32,
        name: &'static str,
    }

    impl PartialEq for &Dog {
        fn eq(&self, o: &&Dog) -> bool {
            self.age == o.age
        }
    }
    impl PartialEq<Dog> for &Dog {
        fn eq(&self, o: &Dog) -> bool {
            self.age == o.age + 1
        }
    }
    impl PartialEq<&Dog> for Dog {
        fn eq(&self, o: &&Dog) -> bool {
            self.age + 1 == o.age
        }
    }
    impl PartialEq<()> for &Dog {
        fn eq(&self, _: &()) -> bool {
            self.age == 0
        }
    }
    impl PartialEq<&Dog> for () {
        fn eq(&self, o: &&Dog) -> bool {
            o.age == 9
        }
    }
    impl Eq for &Dog {}
    impl PartialOrd for &Dog {
        fn partial_cmp(&self, o: &&Dog) -> Option<Ordering> {
            Some(self.cmp(o))
        }
    }
    impl Ord for &Dog {
        fn cmp(&self, o: &&Dog) -> Ordering {
            o.age.cmp(&self.age)
        }
    }
    impl Hash for &Dog {
        fn hash<H: Hasher>(&self, h: &mut H) {
            self.age.hash(h);
        }
    }

    #[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
    struct Leash<'a> {
        dog: &'a Dog,
        len: u8,
    }
    #[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
    enum Seat<'a> {
        Empty,
        Taken(&'a Dog),
    }

    fn same<T: PartialEq<U>, U>(a: T, b: U) -> bool {
        a == b
    }
    fn same_ref<T: PartialEq<U> + ?Sized, U: ?Sized>(a: &T, b: &U) -> bool {
        a.eq(b) && !a.ne(b) && a == b && !(a != b)
    }
    fn most<T: Ord>(a: T, b: T) -> T {
        a.max(b)
    }
    fn less<T: PartialOrd>(a: &T, b: &T) -> (bool, bool, bool, bool) {
        (a < b, a <= b, a > b, a >= b)
    }

    pub fn main() {
        let (a, b, c, d) = (Dog { age: 1, name: "a" }, Dog { age: 1, name: "b" }, Dog { age: 2, name: "c" }, Dog { age: 0, name: "d" });
        println!("{} {} {} {}", &a == &b, &a != &b, &a == &c, &a != &c);
        println!("{} {} {}", &c == a, a == &c, &a == a);
        println!("{} {} {} {}", &d == (), &a == (), () == &a, () != &a);
        println!("{} {}", Some(&a) == Some(&b), Some(&a) == Some(&c));
        println!("{} {}", (&a, 1) == (&b, 1), (&a, 1) != (&c, 1));
        println!("{} {}", [&a, &c] == [&b, &c], [&a, &c] == [&b, &a]);
        println!("{} {}", vec![&a, &c] == vec![&b, &c], vec![&a, &c] == vec![&b, &a]);
        println!("{} {}", vec![&a, &c][..] == [&b, &c][..], &vec![&a, &c][1..] != &[&b, &c][..1]);
        println!("{} {}", Leash { dog: &a, len: 1 } == Leash { dog: &b, len: 1 }, Leash { dog: &a, len: 1 } == Leash { dog: &c, len: 1 });
        println!("{} {}", Seat::Taken(&a) == Seat::Taken(&b), Seat::Taken(&a) == Seat::Empty);
        println!("{} {}", vec![&a, &c].contains(&&b), vec![&a, &c].contains(&&d));
        let mut v = vec![&a, &b, &c, &c, &a];
        v.dedup();
        println!("{}", v.iter().map(|d| d.name).collect::<String>());
        v.sort();
        println!("{}", v.iter().map(|d| d.name).collect::<String>());
        v.reverse();
        println!("{}", v.iter().map(|d| d.name).collect::<String>());
        println!("{} {}", v.iter().max().unwrap().name, v.iter().min().unwrap().name);
        println!("{:?} {:?}", v.binary_search_by(|x| (&d).cmp(x)), v.iter().position(|x| *x == &c));
        assert!(&a == &b);
        println!("{} {} {}", same(&a, &b), same(&c, a.twin()), same(&d, ()));
        println!("{} {}", same_ref(&&a, &&b), same(&&a, &&b));
        println!("{} {}", most(&a, &c).name, most(&a, &b).name);
        println!("{:?} {:?}", less(&&a, &&c), less(&Some(&a), &None));
        println!("{:?} {:?} {:?}", (&a).partial_cmp(&&c), Some(&a).cmp(&Some(&c)), (&a, 1).cmp(&(&b, 0)));
        println!("{:?}", Leash { dog: &a, len: 1 }.cmp(&Leash { dog: &c, len: 0 }));
        println!("{:?}", Seat::Taken(&a) < Seat::Taken(&c));
        let set: HashSet<&Dog> = [&a, &b, &c, &d].into_iter().collect();
        println!("{} {}", set.len(), set.get(&&b).unwrap().name);
        let mut map = HashMap::new();
        for x in [&a, &b, &c, &d] {
            *map.entry(Leash { dog: x, len: 0 }).or_insert(0) += 1;
        }
        println!("{} {}", map.len(), map[&Leash { dog: &b, len: 0 }]);
        let tree: BTreeSet<&Dog> = [&a, &b, &c, &d].into_iter().collect();
        println!("{:?}", tree.iter().map(|d| d.name).collect::<Vec<_>>());
        let tree: BTreeMap<Option<&Dog>, i32> = [(Some(&a), 1), (None, 2), (Some(&b), 3), (Some(&c), 4)].into_iter().collect();
        println!("{:?} {:?}", tree.values().collect::<Vec<_>>(), tree.get(&Some(&b)));
    }
    impl Dog {
        fn twin(&self) -> Dog {
            Dog { age: self.age, name: self.name }
        }
    }
}

mod of_an_enum {
    use std::cmp::Ordering;
    #[derive(Clone, Copy, Debug)] enum E { A, B(i32), C }
    impl E { fn n(&self) -> i32 { match self { E::A => 0, E::B(n) => *n, E::C => 1 } } }
    impl PartialEq for &E { fn eq(&self, o: &&E) -> bool { self.n() == o.n() } }
    impl Eq for &E {}
    impl PartialOrd for &E { fn partial_cmp(&self, o: &&E) -> Option<Ordering> { o.n().partial_cmp(&self.n()) } }
    impl Ord for &E { fn cmp(&self, o: &&E) -> Ordering { self.partial_cmp(o).unwrap() } }
    #[derive(PartialEq, PartialOrd)] struct H<'a>(&'a E, f64);
    pub fn main() {
        let (a, b, c) = (E::A, E::B(1), E::C);
        println!("{} {} {}", &a == &b, &b == &c, &b != &c);
        println!("{} {}", Some(&b) == Some(&c), vec![&b, &a] == [&c, &a]);
        println!("{} {}", H(&b, 1.0) == H(&c, 1.0), H(&b, f64::NAN) == H(&b, f64::NAN));
        println!("{:?} {:?}", H(&a, 1.0).partial_cmp(&H(&b, 1.0)), H(&b, 1.0) < H(&c, 2.0));
        let mut v = vec![&a, &b, &c]; v.sort(); println!("{v:?}"); v.dedup(); println!("{v:?}");
        let x = &E::B(1); let y = &x; println!("{}", *y == &c);
        let l = [E::A, E::C]; println!("{} {}", l.iter().eq([&a, &b]), l.iter().any(|x| x == &b));
        println!("{:?}", l.iter().max());
    }
}

mod of_some {
    use std::collections::HashSet; use std::hash::*;
    struct W<T>(T);
    struct N;
    impl PartialEq for &W<i32> { fn eq(&self, o: &Self) -> bool { self.0 / 10 == o.0 / 10 } }
    impl PartialEq for W<u8> { fn eq(&self, o: &Self) -> bool { self.0 % 10 == o.0 % 10 } }
    impl PartialEq for &&W<N> { fn eq(&self, _: &Self) -> bool { false } }
    trait K { fn k(&self) -> i32; }
    struct G<T>(T);
    impl<T: K> PartialEq for &G<T> { fn eq(&self, o: &Self) -> bool { self.0.k() == o.0.k() } }
    impl<T: K> Eq for &G<T> {}
    impl<T: K> Hash for &G<T> { fn hash<H: Hasher>(&self, h: &mut H) { self.0.k().hash(h) } }
    impl K for i32 { fn k(&self) -> i32 { *self } }
    impl K for &str { fn k(&self) -> i32 { self.len() as i32 } }
    pub fn main() {
        println!("{} {}", &W(1) == &W(2), Some(&W(11)) == Some(&W(1)));
        println!("{} {}", W(1u8) == W(11), Some(&W(1u8)) == Some(&W(12)));
        println!("{}", [&&W(N)] == [&&W(N)]);
        println!("{} {}", [&G(1)] == [&G(1)], [&G("ab")] == [&G("cd")]);
        let (a, b) = (G("xy"), G("zz"));
        let s: HashSet<&G<&str>> = [&a, &b].into_iter().collect(); println!("{}", s.len());
    }
}

fn main() {
    everywhere::main();
    of_an_enum::main();
    of_some::main();
}
