#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    Dot(i32),
    Line { from: i32, to: i32 },
}

struct Loud(&'static str);
impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn grow(s: &mut Shape) {
    match s {
        &mut Shape::Dot(ref mut n) => *n += 1,
        &mut Shape::Line { from: _, ref mut to } => *to *= 2,
    }
}

fn main() {
    let mut a = Shape::Dot(1);
    let b = a;
    grow(&mut a);
    println!("{:?} {:?}", a, b);
    let mut c = Shape::Line { from: 1, to: 2 };
    let d = c;
    grow(&mut c);
    if let &mut Shape::Line { ref mut from, .. } = &mut c {
        *from -= 5;
    }
    println!("{:?} {:?}", c, d);
    let mut pair = (Some(3u8), [Some(4u8), None]);
    let kept = pair;
    let &mut (ref mut x, [ref mut y, _]) = &mut pair;
    if let &mut Some(ref mut n) = x {
        *n = 30;
    }
    *y = None;
    println!("{:?} {:?}", pair, kept);
    let held = (Loud("one"), 5);
    let &(ref l, n) = &held;
    println!("{} {}", l.0, n);
    let &(ref m, _) = &(Loud("two"), 6);
    println!("{}", m.0);
}
