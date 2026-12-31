// A Copy type with a Clone of its own: `clone` asks it, in lists, iterators and closures as well, and a copy does not.
#![allow(warnings)]
mod lists {
    #[derive(Debug, Copy)]
    struct C(i32);
    impl Clone for C {
        fn clone(&self) -> C {
            print!("C{} ", self.0);
            C(self.0 + 50)
        }
    }
    pub fn main() {
        let i = vec![C(1)].into_iter();
        let j = i.clone();
        println!("{:?}", j);
        let v = vec![C(3)];
        let w = v.clone();
        let k = v[0];
        println!("{w:?} {k:?}");
        let r: Box<[C]> = Box::from(&v[..]);
        println!("{r:?}");
        let c = C(5);
        let f = move || c;
        let g = f.clone();
        println!("{:?}", g());
    }
}

mod closures {
    #[derive(Debug, Copy)]
    struct C(i32);
    impl Clone for C {
        fn clone(&self) -> C {
            print!("C{} ", self.0);
            C(self.0 + 50)
        }
    }
    #[derive(Debug, Clone, Copy)]
    struct S {
        c: C,
        n: i32,
    }
    fn twice<F: Fn() -> C + Copy>(f: F) -> (C, C) {
        let g = f;
        (f(), g())
    }
    fn cl<F: Fn() -> C + Clone>(f: &F) -> (C, C) {
        let g = f.clone();
        let h = g.clone();
        (g(), h())
    }
    pub fn main() {
        let c = C(5);
        let f = move || c;
        println!("{:?}", twice(f));
        println!("{:?}", cl(&f));
        let g = f;
        println!("{:?} {:?}", g(), f());
        let h = f.clone();
        println!("{:?}", h());
        let s = S { c: C(7), n: 1 };
        let f = move || s.c;
        println!("{:?} {:?}", twice(f), cl(&f));
        let mut n = s;
        n.n += 1;
        let f = move || n.c;
        n.c.0 = 9;
        println!("{:?} {:?} {n:?}", twice(f), cl(&f));
        let k = [f; 2];
        println!("{:?}", k.clone()[0]());
        println!("{:?}", c);
    }
}

mod joined {
    pub fn main() {
        let l = vec![vec![1, 2].into_boxed_slice(), vec![3].into_boxed_slice()];
        let e = vec![7].into_boxed_slice();
        println!("{:?}", [&l[..1], &l[1..]].join(&e));
        println!("{:?}", l.join(&9));
        println!("{:?}", l.join(&e[..]));
        println!("{:?}", l.join(&*e));
        println!("{:?}", l.join(e.as_ref()));
        let r = &e;
        println!("{:?} {:?}", [&l[..1], &l[1..]].join(r), l.join(&**r));
    }
}

fn main() {
    lists::main();
    closures::main();
    joined::main();
}
