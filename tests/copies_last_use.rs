// A value that is Copy may go as it is where nobody can tell: at the only mention of a variable, or when it is taken
// out of something that was only just made. Everywhere else a change must stay with who made it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct P {
    a: i32,
    b: [i32; 2],
}

fn make(n: i32) -> (P, P) {
    (P { a: n, b: [n, n] }, P { a: n + 1, b: [n + 1; 2] })
}

fn maybe(n: i32) -> Option<P> {
    if n > 0 { Some(P { a: n, b: [n; 2] }) } else { None }
}

fn eat(mut p: P) -> bool {
    p.a += 100;
    p.b[0] += 100;
    p.a % 2 == 0
}

fn bump(mut p: P) -> P {
    p.b[1] += 1;
    p
}

struct Holder {
    top: Option<P>,
    list: [P; 2],
    n: i32,
}

impl Holder {
    fn top(&self) -> Option<P> {
        self.top
    }
    fn both(&self) -> (P, P) {
        (self.list[0], self.list[1])
    }
    fn next(&mut self) -> Option<P> {
        match self.top {
            None => maybe(self.n),
            ref mut some => some.take(),
        }
    }
    fn grow(&mut self) -> i32 {
        match self.top {
            Some(ref mut p) if p.a < 5 => {
                p.a += 1;
                p.b[0] += p.a;
                p.a
            }
            Some(P { ref mut a, ref mut b }) => {
                std::mem::swap(a, &mut b[1]);
                *a
            }
            None => {
                self.top = maybe(3);
                0
            }
        }
    }
}

fn guards() {
    for n in 1..4 {
        let s = match maybe(n) {
            Some(x) if eat(x) => format!("ate {:?}", x),
            Some(mut y) => {
                y.a -= 1;
                format!("left {:?}", bump(y))
            }
            None => String::new(),
        };
        println!("{}", s);
        let kept = maybe(n);
        match kept {
            Some(x) if eat(x) => println!("even"),
            Some(z) => println!("odd {:?}", z),
            None => {}
        }
        println!("{:?}", kept);
    }
}

fn wholes() {
    let mut w @ (mut p, q) = make(1);
    p.a = 50;
    w.0.b[0] = 60;
    println!("{:?} {:?} {:?}", w, p, q);
    match maybe(4) {
        mut o @ Some(mut p) => {
            p.a = 9;
            println!("{:?} {:?}", o, p);
            if let Some(x) = &mut o {
                x.b[1] = 8;
            }
            println!("{:?} {:?}", o, p);
        }
        None => {}
    }
}

fn loops() {
    let base = P { a: 1, b: [1, 1] };
    let mut out = Vec::new();
    for i in 0..3 {
        let mut c = base;
        c.a += i;
        out.push(c);
    }
    println!("{:?}", out);
    let again = P { a: 2, b: [2, 2] };
    let mut all = Vec::new();
    while all.len() < 2 {
        all.push(again);
    }
    all[0].b[0] = 7;
    println!("{:?}", all);
    let held = P { a: 3, b: [3, 3] };
    let give = move || held;
    let mut one = give();
    one.b[0] = 11;
    println!("{:?} {:?}", one, give());
    let part = [0, 1];
    let mut grid = [part; 3];
    grid[0][0] = 5;
    println!("{:?}", grid);
    let mut tries = 0;
    loop {
        let from = out[0];
        let mut to = from;
        to.a += 40;
        tries += 1;
        if tries == 2 {
            println!("{:?} {:?}", to, out[0]);
            break;
        }
    }
}

fn parts() {
    let arr = [make(1).0, make(2).0, make(3).0];
    let [mut first, mut rest @ ..] = arr;
    first.b[0] = 21;
    rest[0].b[0] = 22;
    println!("{:?} {:?} {:?}", arr, first, rest);
    let t = make(5);
    let (mut l, r) = t;
    l.b[0] = 23;
    println!("{:?} {:?} {:?}", t, l, r);
    let moved = r;
    let mut last = moved;
    last.b[1] = 24;
    println!("{:?} {:?}", r, last);
}

#[derive(Clone, Debug)]
enum Shape {
    One(P, String),
    None,
}

fn again(s: &Shape) -> Shape {
    s.clone()
}

fn main() {
    let shape = Shape::One(make(9).0, String::from("nine"));
    if let Shape::One(mut p, mut s) = again(&shape) {
        p.b[0] = 41;
        s.push('!');
        println!("{:?} {:?} {:?}", shape, p, s);
    }
    println!("{:?}", again(&Shape::None));
    guards();
    wholes();
    loops();
    parts();
    let mut h = Holder { top: maybe(4), list: [make(7).0, make(8).0], n: 2 };
    if let Some(mut p) = h.top() {
        p.b[0] = 31;
        println!("{:?} {:?}", p, h.top);
    }
    let (mut x, y) = h.both();
    x.b[0] = 32;
    println!("{:?} {:?} {:?}", x, y, h.list);
    println!("{} {}", h.grow(), h.grow());
    println!("{:?}", h.top);
    println!("{:?} {:?}", h.next(), h.next());
    println!("{:?} {}", h.top, 1);
    println!("{}", h.grow());
    println!("{:?}", h.top);
}
