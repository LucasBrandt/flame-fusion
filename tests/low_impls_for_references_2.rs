// More impls for references, in programs where those are places: of `&mut &[T; N]`, `&&String` and `&&Cell<T>`.
#![allow(warnings)]
mod m0 {
    trait W {
        fn w(&self) -> String;
        fn d(&self) -> String {
            format!("dflt {}", self.w())
        }
        fn m(&mut self) -> String {
            format!("dm {}", self.w())
        }
        fn by(self) -> String
        where
            Self: Sized,
        {
            format!("dby {}", self.d())
        }
    }
    fn gv<T: W>(mut x: T) -> String {
        let a = x.m();
        a + &x.by()
    }
    fn dy(x: &dyn W) -> String {
        x.d() + &x.w()
    }
    impl W for String {
        fn w(&self) -> String {
            "w1".to_string()
        }
    }
    impl W for bool {
        fn w(&self) -> String {
            "w5".to_string()
        }
    }
    impl<T: W + ?Sized> W for &T {
        fn w(&self) -> String {
            format!("w6({})", (&**self).w())
        }
        fn d(&self) -> String {
            format!("d6({})", (&**self).d())
        }
    }
    impl<T: W, const N: usize> W for [T; N] {
        fn w(&self) -> String {
            format!("w8({})", self.iter().map(|x| x.w()).collect::<Vec<_>>().join("/"))
        }
    }
    impl<T: W> W for &mut T {
        fn w(&self) -> String {
            format!("w10({})", (&**self).w())
        }
        fn d(&self) -> String {
            format!("d10({})", (&**self).d())
        }
    }
    pub fn main() {
        {
            let mut t2 = String::from("st");
            let x: &dyn W = &t2;
            println!("5 {}", gv(x));
        }
        {
            let mut t5 = [true, true];
            let mut t6 = &t5;
            let x: &mut &[bool; 2] = &mut t6;
            println!("17 {}", dy(&x as &dyn W));
        }
    }
}
mod m1 {
    trait W {
        fn w(&self) -> String;
        fn d(&self) -> String {
            format!("dflt {}", self.w())
        }
        fn m(&mut self) -> String {
            format!("dm {}", self.w())
        }
        fn by(self) -> String
        where
            Self: Sized,
        {
            format!("dby {}", self.d())
        }
    }
    fn gv<T: W>(mut x: T) -> String {
        let a = x.m();
        a + &x.by()
    }
    impl W for &&String {
        fn w(&self) -> String {
            "w5".to_string()
        }
    }
    pub fn main() {
        {
            let mut t1 = String::new();
            let mut t2 = &t1;
            let x: &&String = &t2;
            println!("5 {}", gv(x));
        }
    }
}
mod m2 {
    use std::cell::Cell;
    #[derive()]
    enum E {
        A,
        B(i32),
    }
    trait W {
        fn w(&self) -> String;
        fn d(&self) -> String {
            format!("dflt {}", self.w())
        }
        fn m(&mut self) -> String {
            format!("dm {}", self.w())
        }
        fn by(self) -> String
        where
            Self: Sized,
        {
            format!("dby {}", self.d())
        }
    }
    fn mu<T: W + ?Sized>(x: &mut T) -> String {
        x.m()
    }
    fn dy(x: &dyn W) -> String {
        x.d() + &x.w()
    }
    impl W for i32 {
        fn w(&self) -> String {
            "w1".to_string()
        }
    }
    impl W for E {
        fn w(&self) -> String {
            "w2".to_string()
        }
    }
    impl<T: W> W for Cell<T> {
        fn w(&self) -> String {
            "w5".to_string()
        }
    }
    impl<T: W> W for Vec<T> {
        fn w(&self) -> String {
            format!("w6({})", self.first().map_or(String::new(), |x| x.w()))
        }
    }
    impl<T: W + ?Sized> W for &T {
        fn w(&self) -> String {
            format!("w7({})", (**self).w())
        }
        fn d(&self) -> String {
            format!("d7({})", (&**self).d())
        }
    }
    impl<T: W + ?Sized> W for &mut T {
        fn w(&self) -> String {
            format!("w9({})", (**self).w())
        }
        fn d(&self) -> String {
            format!("d9({})", (**self).d())
        }
    }
    pub fn main() {
        {
            let mut t1 = E::B(1);
            let mut x: &E = &t1;
            println!("1 {}", {
                let mut c = x;
                mu(&mut c)
            });
            println!("8 {}", dy(&x as &dyn W));
        }
        {
            let mut t4 = Cell::new(vec![1, -7]);
            let mut t5 = &t4;
            let x: &&Cell<Vec<i32>> = &t5;
            println!("14 {}", <&&Cell<Vec<i32>>>::d(&x));
            println!("14 {}", {
                let mut c = x;
                mu(&mut c)
            });
        }
        {
            let x: &str = "lit";
        }
    }
}
fn main() {
    m0::main();
    m1::main();
    m2::main();
}
