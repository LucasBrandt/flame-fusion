// `self as *const Self` in methods of numbers and enums, which are nothing but a value to Ruby: a `&self` is where it is.
use std::fmt::Debug;

trait Addr {
    fn at(&self) -> usize;
    fn by_default(&self) -> usize
    where
        Self: Sized,
    {
        self as *const Self as usize
    }
    fn through(&self) -> usize {
        self.at()
    }
}
impl Addr for i32 {
    fn at(&self) -> usize {
        self as *const i32 as usize
    }
}
impl<T: Addr> Addr for &T {
    fn at(&self) -> usize {
        self as *const &T as usize
    }
}
impl<T: Addr> Addr for Box<T> {
    fn at(&self) -> usize {
        self as *const Box<T> as usize
    }
}
fn generic<T: Addr>(x: &T) -> bool {
    x.at() == x as *const T as usize && x.by_default() == x.at() && T::at(x) == Addr::at(x) && x.through() == x.at()
}
fn object(x: &dyn Addr) -> usize {
    x.at()
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Color {
    Red,
    Mixed(u8, u8),
}
impl Color {
    fn is(&self, other: &Color) -> bool {
        std::ptr::eq(self, other)
    }
    fn me(&self) -> &Self {
        self
    }
    fn again(&self) -> &Color {
        self.me()
    }
    fn first(&self) -> Option<&u8> {
        match self {
            Color::Red => None,
            Color::Mixed(a, _) => Some(a),
        }
    }
    fn found_in(&self, all: &[Color]) -> Option<usize> {
        all.iter().position(|c| c.is(self))
    }
    fn kept(self) -> bool {
        let there = &self as *const Color;
        self.me() as *const Color == there
    }
}

fn show<T: Debug>(x: T) {
    println!("{:?}", x);
}

fn main() {
    let i = 1;
    let r = &i;
    let rr = &r;
    let b = Box::new(2);
    let br = &b;
    let ai = &i as *const i32 as usize;
    let ar = &r as *const &i32 as usize;
    let arr = &rr as *const &&i32 as usize;
    let ab = &b as *const Box<i32> as usize;
    println!("{} {} {}", ai == i.at(), ai == r.at(), ai == Addr::at(&i));
    println!("{} {} {}", ar == rr.at(), ar == Addr::at(&r), ar == Addr::at(rr));
    println!("{} {} {}", arr == (&rr).at(), arr == Addr::at(&rr), arr == <&&i32>::at(&rr));
    println!("{} {} {}", ab == b.at(), ab == br.at(), ab == Addr::at(&b));
    println!("{} {} {} {} {}", generic(&i), generic(&r), generic(&rr), generic(&b), generic(&br));
    println!("{} {} {} {}", object(&i) == ai, object(&r) == ar, object(&rr) == arr, object(&b) == ab);
    println!("{} {}", i.by_default() == ai, Addr::by_default(&r) == ar);
    println!("{}", [i, 2].iter().map(Addr::at).collect::<Vec<_>>().windows(2).all(|w| w[1] == w[0] + 4));

    let colors = [Color::Red, Color::Mixed(1, 2), Color::Red, Color::Mixed(1, 2)];
    let copy = colors[1];
    println!("{} {} {}", colors[1].is(&colors[1]), colors[1].is(&colors[3]), copy.is(&colors[1]));
    println!("{} {}", colors[1].me().is(&colors[1]), copy.again().is(&copy));
    println!("{:?} {:?} {:?}", colors[3].found_in(&colors), colors[0].me().found_in(&colors), copy.found_in(&colors));
    println!("{:?}", colors.iter().filter(|c| Color::is(c, &colors[2])).count());
    println!("{:?} {}", copy.first(), copy.kept());
    show(colors.iter().map(Color::me).collect::<Vec<_>>());
    let boxed: Vec<Box<dyn Addr>> = vec![Box::new(5), Box::new(6)];
    println!("{}", boxed[0].at() == boxed[0].at() && boxed[0].at() != boxed[1].at());
}
