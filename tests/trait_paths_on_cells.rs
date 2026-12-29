use std::panic::catch_unwind as cu;
trait Inc {
    fn inc(&mut self, n: i32) -> i32;
    fn show(&self) -> String;
    fn own(self) -> Self
    where
        Self: Sized,
    {
        print!("own ");
        self
    }
}
impl Inc for i32 {
    fn inc(&mut self, n: i32) -> i32 {
        *self += n;
        *self
    }
    fn show(&self) -> String {
        format!("<{self}>")
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
enum E {
    A,
    B(i32),
}
impl Inc for E {
    fn inc(&mut self, n: i32) -> i32 {
        *self = match *self {
            E::A => E::B(n),
            E::B(k) => E::B(k + n),
        };
        n
    }
    fn show(&self) -> String {
        format!("{self:?}")
    }
}
impl E {
    fn flip(&mut self) -> &mut E {
        *self = if *self == E::A { E::B(1) } else { E::A };
        self
    }
    fn get(&mut self) -> Option<&mut i32> {
        if let E::B(x) = self {
            Some(x)
        } else {
            None
        }
    }
}
struct S {
    n: i32,
    e: E,
    v: Vec<E>,
}
impl S {
    fn n(&mut self) -> &mut i32 {
        print!("n() ");
        &mut self.n
    }
    fn e(&mut self) -> &mut E {
        print!("e() ");
        &mut self.e
    }
    fn v(&mut self, i: usize) -> &mut E {
        print!("v{i}() ");
        &mut self.v[i]
    }
}
fn g<T: Inc>(mut t: T, n: i32) -> (i32, T) {
    let r = t.inc(n);
    let r = r + Inc::inc(&mut t, 1);
    (r, t)
}
fn h<T: Inc + ?Sized>(t: &mut T) -> String {
    t.inc(1);
    T::inc(t, 2);
    t.show()
}
fn dy(t: &mut dyn Inc) -> i32 {
    t.inc(5) + Inc::inc(t, 1)
}
fn main() {
    let mut s = S { n: 1, e: E::A, v: vec![E::A, E::B(5)] };
    println!("{}", Inc::inc(s.n(), 2));
    println!("{}", Inc::inc(s.e(), 2));
    println!("{}", E::inc(s.v(1), 2));
    println!("{}", <i32 as Inc>::inc(s.n(), 3));
    println!("{} {:?} {:?}", s.n, s.e, s.v);
    println!("{:?} {:?}", g(1, 2), g(E::A, 2));
    println!("{} {}", h(&mut s.n), h(&mut s.v[0]));
    println!("{} {}", dy(&mut s.n), dy(&mut s.e));
    println!("{} {:?} {:?}", s.n, s.e, s.v);
    s.e().flip().flip().inc(4);
    println!("{:?}", s.e);
    E::flip(s.v(0));
    s.v[0].flip();
    println!("{:?}", s.v);
    if let Some(x) = s.v[1].get() {
        *x = 70;
    }
    if let Some(x) = s.v(1).get() {
        *x += 1;
    }
    println!("{:?}", s.v);
    for e in &mut s.v {
        e.inc(1);
        e.flip();
    }
    println!("{:?}", s.v);
    let mut bx: Box<dyn Inc> = Box::new(5);
    bx.inc(1);
    println!("{}", bx.show());
    let mut bs: Vec<Box<dyn Inc>> = vec![Box::new(1), Box::new(E::A)];
    for b in bs.iter_mut() {
        b.inc(2);
    }
    println!("{:?}", bs.iter().map(|b| b.show()).collect::<Vec<_>>());
    let e = s.e.own();
    println!("{e:?}");
    let mut en = E::B(1);
    let r = &mut en;
    r.inc(1);
    let r2 = &mut *r;
    r2.flip();
    *r = E::B(9);
    println!("{en:?}");
    let c = en;
    en.inc(1);
    println!("{c:?} {en:?}");
    println!("{:?}", cu(|| [Some(200u8), Some(100), None].into_iter().sum::<Option<u8>>()).is_err());
    println!("{:?} {:?}", [Some(1), None].into_iter().sum::<Option<i32>>(), ["1", "2"].iter().map(|x| x.parse::<i32>()).sum::<Result<i32, _>>());
    println!("{:?}", cu(|| (1..=30).product::<i32>()).is_err());
    println!("{:?}", cu(|| [1i32, i32::MAX, -5].iter().sum::<i32>()).is_err());
    println!("{:?}", cu(|| [i8::MAX, 1].iter().fold(0, |a, b| a + b)).is_err());
    println!("{:?}", cu(|| (250u8..).nth(6)).is_err());
    println!("{:?}", cu(|| (0u8..=255).len2()).is_err());
    println!(
        "{:?}",
        cu(|| {
            let mut i = 0u8;
            let mut n = 0;
            while i <= 255 {
                i += 1;
                n += 1;
            }
            n
        })
        .is_err()
    );
    println!("{:?}", cu(|| (0..3u32).map(|x| x - 1).count()).is_err());
    println!("{:?}", cu(|| (0..3u32).map(|x| x - 1).last()).is_err());
    println!("{:?}", cu(|| (0..3usize).rev().map(|x| x - 1).any(|x| x == 0)));
}
trait L {
    fn len2(self) -> usize;
}
impl L for std::ops::RangeInclusive<u8> {
    fn len2(self) -> usize {
        self.map(|x| x as usize).sum::<usize>()
    }
}
