mod iterators {
    struct A(i32); struct B(i32);
    impl PartialEq<B> for A { fn eq(&self, o: &B) -> bool { self.0 == o.0 + 1 } }
    struct D(i32);
    impl PartialEq for &D { fn eq(&self, o: &&D) -> bool { self.0 == o.0 } }
    impl PartialEq<D> for &D { fn eq(&self, o: &D) -> bool { self.0 == o.0 + 1 } }
    pub fn main() {
        println!("{} {}", [A(2)].iter().eq([B(1)].iter()), [A(2)].iter().ne([B(2)].iter()));
        println!("{} {}", [A(2)].iter().eq(&[B(1), B(2)]), vec![A(2), A(5)].into_iter().eq(vec![4, 9].iter().map(|n| B(n / 2 - 1 + n % 2 * 1))));
        let l = [D(2), D(3)];
        println!("{} {}", l.iter().eq(l.iter()), l.iter().eq([D(1), D(2)]));
        println!("{} {}", [&l[0]].iter().ne(&[D(1)]), l.iter().eq(l.iter().map(|d| D(d.0))));
        let v = vec![&l[0]];
        println!("{}", vec![v].iter().eq(&[[D(1)]]));
    }
}

mod lists {
    struct A(i32); struct B(i32);
    impl PartialEq<B> for A { fn eq(&self, o: &B) -> bool { self.0 == o.0 + 1 } }
    pub fn main() {
        println!("{} {}", vec![A(2)] == [B(1)], vec![vec![A(2)]] == vec![[B(1)]]);
        println!("{} {}", vec![A(2)][..] != [B(1)][..], &[&A(2)] == &[&B(1)]);
        assert_eq!(vec![A(2)].len(), 1);
        println!("{}", same(&vec![A(2)], &[B(1)]) );
    }
    fn same<T: PartialEq<U>, U>(a: &T, b: &U) -> bool { a == b && a.eq(b) && !a.ne(b) }
}

mod references {
    #[derive(Debug)]
    struct D(i32);
    impl PartialEq for &D { fn eq(&self, o: &&D) -> bool { self.0 == o.0 } }
    impl PartialEq<D> for &D { fn eq(&self, o: &D) -> bool { self.0 == o.0 + 1 } }
    impl PartialEq<&D> for D { fn eq(&self, o: &&D) -> bool { self.0 + 1 == o.0 } }
    impl PartialEq<&mut D> for &D { fn eq(&self, o: &&mut D) -> bool { self.0 == o.0 + 2 } }
    impl PartialEq<()> for &D { fn eq(&self, _: &()) -> bool { self.0 == 3 } }
    impl PartialEq<&D> for () { fn eq(&self, o: &&D) -> bool { o.0 == 3 } }
    fn same<T: PartialEq<U>, U>(a: T, b: U) -> bool { let x = a == b; let y = a.eq(&b); let z = !a.ne(&b); assert!(x == y && y == z); x }
    pub fn main() {
        let (a, b, c) = (D(3), D(3), D(2));
        println!("{} {}", vec![&a] == [D(2)], [&D(2)] == [&b]);
        println!("{} {}", vec![&a] == vec![&b], vec![&a][..] == [D(3)][..]);
        println!("{} {}", vec![vec![&a]] == vec![[D(2)]], &vec![&a] != &vec![D(2)]);
        println!("{} {}", same(vec![&a], [D(2)]), same(vec![&a], [&c]));
        println!("{} {}", vec![&a] == [(); 1], vec![()] == [&c]);
        println!("{} {}", vec![&a] == [&mut D(1)], [&&a] == [&&b]);
        println!("{} {}", [&&a] == [&D(2)], same(&&a, &&b));
        assert_eq!(vec![&a], [D(2)]); assert_ne!(vec![&a], [D(3)]);
        assert_eq!(&a, D(2)); assert_eq!(&a, ()); assert_eq!((), &a); assert_eq!(&a, &mut D(1)); assert_eq!(D(2), &a);
    }
}

fn main() {
    iterators::main();
    lists::main();
    references::main();
}
