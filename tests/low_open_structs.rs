// Raw pointers to structs that end in a trait object or a slice, made from ones that end in something with a size.
#![allow(dangerous_implicit_autorefs)]
mod objects {
    trait T {
        fn go(&self) -> i32;
        fn up(&mut self);
    }
    #[derive(Debug, Clone)]
    struct A(i32);
    impl T for A {
        fn go(&self) -> i32 {
            self.0
        }
        fn up(&mut self) {
            self.0 += 1
        }
    }
    impl T for i32 {
        fn go(&self) -> i32 {
            *self * 10
        }
        fn up(&mut self) {
            *self += 1
        }
    }
    #[derive(Debug)]
    struct F<X: ?Sized> {
        n: i32,
        s: String,
        f: X,
    }
    fn by_mut(x: &mut F<dyn T>) {
        x.n += 1;
        x.s.push('m');
        x.f.up();
        println!("{}", x.f.go());
    }
    fn by_ref(x: &F<dyn T>) -> i32 {
        x.n + x.f.go()
    }
    pub fn main() {
        let mut a = F {
            n: 1,
            s: "a".into(),
            f: A(5),
        };
        by_mut(&mut a);
        println!("{:?} {}", a, a.f.go());
        println!("{}", by_ref(&a));
        a.f.0 = 50;
        println!("{} {:?}", by_ref(&a), a);
        let mut b = F {
            n: 1,
            s: "b".into(),
            f: 7,
        };
        by_mut(&mut b);
        println!("{:?} {}", b, b.f.go());
        println!("{}", by_ref(&b));
        b.f += 1;
        println!("{:?} {}", b, b.f + 1);
        let p: *mut F<dyn T> = &mut a;
        unsafe {
            (*p).n = 77;
            (*p).f.up();
            (*p).s = "new".into();
            println!("{}", (*p).f.go());
        }
        println!("{:?}", a);
        let p: *mut F<dyn T> = &mut b;
        unsafe {
            (*p).n = 78;
            (*p).f.up();
            println!("{}", (*p).f.go());
            let q = &*p;
            println!("{}", by_ref(q));
            by_mut(&mut *p);
        }
        println!("{:?}", b);
    }
}
mod slices {
    #[derive(Debug)]
    struct F<X: ?Sized> {
        n: i32,
        f: X,
    }
    pub fn main() {
        let c: *const F<[i32]> = &F { n: 1, f: [1, 2, 3] };
        unsafe {
            println!("{} {} {}", (&*c).f[0], (*c).f.len(), (*c).n);
            println!("{:?}", &*c);
        }
        let mut g = F { n: 2, f: [4, 5] };
        let c: *mut F<[i32]> = &mut g;
        unsafe {
            (*c).n = 7;
            (*c).f[1] = 9;
            println!("{:?} {}", &(*c).f, std::mem::size_of_val(&*c));
            let r = &mut *c;
            r.f.reverse();
            r.n += 1;
        }
        println!("{:?}", g);
        let r: &F<[i32]> = &g;
        println!("{} {}", r.f.len(), std::ptr::addr_eq(r, &g));
        let p = r as *const F<[i32]>;
        println!("{:?}", unsafe { &(*p).f[1..] });
    }
}
fn main() {
    objects::main();
    slices::main();
}
