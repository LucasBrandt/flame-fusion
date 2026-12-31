// Each pass of a loop has a variable of its own, whose address may be taken.
#![allow(warnings)]

mod borrowed {
    fn f(x: &mut Box<dyn Fn() -> i32>) -> i32 {
        let k = x();
        *x = Box::new(move || k + 1);
        k
    }
    pub fn main() {
        let l: Vec<Box<dyn Fn() -> i32>> = vec![Box::new(|| 1), Box::new(|| 5), Box::new(|| 9)];
        for mut b in l {
            print!("{} ", f(&mut b));
            print!("{} ", f(&mut b));
            println!("{}", b());
        }
        for mut n in [1, 5, 9] {
            let p = &raw mut n;
            unsafe {
                *p += 1;
            }
            let q = &mut n;
            *q += 1;
            println!("{n}");
        }
    }
}

mod raw {
    fn up(p: *mut i32) {
        unsafe {
            *p += 1;
        }
    }
    fn a() {
        for mut b in [1, 2, 3] {
            up(&raw mut b);
            print!("{b} ");
        }
        let mut b = 7;
        up(&raw mut b);
        println!("{b}");
    }
    fn c() {
        let f = |mut b: i32| {
            up(&raw mut b);
            b
        };
        print!("{} {} {} ", f(1), f(2), f(3));
        let mut b = 7;
        up(&raw mut b);
        println!("{b}");
    }
    fn d() {
        let mut l = vec![1, 2, 3];
        while let Some(mut b) = l.pop() {
            up(&raw mut b);
            print!("{b} ");
        }
        let mut b = 7;
        up(&raw mut b);
        println!("{b}");
    }
    fn e() {
        let mut l = vec![1, 2, 3];
        loop {
            if let Some(mut b) = l.pop() {
                up(&raw mut b);
                print!("{b} ");
            } else {
                break;
            }
        }
        let mut b = 7;
        up(&raw mut b);
        println!("{b}");
    }
    fn g() {
        let mut l = vec![1, 2, 3];
        loop {
            match l.pop() {
                Some(mut b) if b > 0 => {
                    up(&raw mut b);
                    print!("{b} ");
                }
                _ => break,
            }
        }
        let mut b = 7;
        up(&raw mut b);
        println!("{b}");
    }
    fn h() {
        let mut l = vec![1, 2, 3];
        loop {
            let Some(mut b) = l.pop() else { break };
            up(&raw mut b);
            print!("{b} ");
        }
        let mut b = 7;
        up(&raw mut b);
        println!("{b}");
    }
    fn i() {
        for (mut b, mut k) in [(1, 2), (3, 4)] {
            up(&raw mut b);
            up(&raw mut k);
            print!("{b} {k} ");
        }
        let (mut b, mut k) = (7, 8);
        up(&raw mut b);
        up(&raw mut k);
        println!("{b} {k}");
    }
    fn j() {
        let v: Vec<i32> = [1, 2, 3]
            .into_iter()
            .map(|mut b| {
                up(&raw mut b);
                b
            })
            .collect();
        let mut b = 7;
        up(&raw mut b);
        println!("{b} {v:?}");
    }
    fn k() {
        let mut n = 0;
        while n < 3 {
            let mut b = n;
            up(&raw mut b);
            print!("{b} ");
            n += 1;
        }
        for x in 0..3 {
            let mut b = x;
            up(&raw mut b);
            print!("{b} ");
        }
        let mut b = 7;
        up(&raw mut b);
        println!("{b}");
    }
    fn l() {
        let mut b = 7;
        up(&raw mut b);
        for mut b in [1, 2, 3] {
            up(&raw mut b);
            print!("{b} ");
        }
        for mut b in [1, 2, 3] {
            up(&raw mut b);
            print!("{b} ");
        }
        println!("{b}");
    }
    fn m() {
        for mut b in [1, 2] {
            for mut b in [b, b + 5] {
                up(&raw mut b);
                print!("{b} ");
            }
            up(&raw mut b);
            print!("{b} ");
        }
        println!();
    }
    pub fn main() {
        a();
        c();
        d();
        e();
        g();
        h();
        i();
        j();
        k();
        l();
        m();
    }
}

fn main() {
    borrowed::main();
    raw::main();
}
