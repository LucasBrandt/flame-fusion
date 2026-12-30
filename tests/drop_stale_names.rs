// A variable that a `let` would have filled, had it got that far, next to others of its name: what was bound by a
// pattern that did not fit in the end, or only looked at, is not this one's to drop.
struct D(i32);

impl Drop for D {
    fn drop(&mut self) {
        print!("~{} ", self.0);
    }
}

struct P {
    a: D,
    b: D,
}

enum E {
    One(D),
    Two(D, D),
}

fn d(n: i32) -> D {
    if n == 8 {
        panic!("eight");
    }
    print!("+{} ", n);
    D(n)
}

fn pair() -> P {
    P { a: d(7), b: d(8) }
}

fn borrowed_part() {
    let e = E::Two(d(3), d(5));
    {
        if let E::Two(a, b) = &e {
            print!("{} {} ", a.0, b.0);
        }
    }
    {
        let P { a, b } = pair();
        print!("{} {} ", a.0, b.0);
    }
}

fn borrowed() {
    let e = d(1);
    {
        let a = &e;
        print!("{} ", a.0);
    }
    {
        let a = d(8);
        print!("{} ", a.0);
    }
}

fn guard() {
    match E::Two(d(3), d(5)) {
        E::Two(a, b) if a.0 > 4 => print!("{} ", b.0),
        E::One(a) => print!("{} ", a.0),
        _ => {}
    }
    let P { a, .. } = pair();
    print!("{} ", a.0);
}

fn half_a_tuple() {
    match (d(3), 4) {
        (a, 5) => print!("{} ", a.0),
        _ => {}
    }
    let a = d(8);
    print!("{} ", a.0);
}

fn if_let() {
    if let (a, 5) = (d(3), 4) {
        print!("{} ", a.0);
    }
    let a = d(8);
    print!("{} ", a.0);
}

fn slice() {
    let x = [d(3), d(4)];
    if let [a, ..] = &x {
        print!("{} ", a.0);
    }
    let a = d(8);
    print!("{} ", a.0);
}

// What comes last in a loop comes before what is first.
fn round() {
    for n in 7.. {
        {
            let a = d(n);
            print!("{} ", a.0);
        }
        match (d(n + 10), n) {
            (a, 5) => print!("{} ", a.0),
            _ => {}
        }
    }
}

fn let_else(n: i32) {
    for m in n.. {
        {
            let a = d(m);
            print!("{} ", a.0);
        }
        let (a, 5) = (d(m + 20), m) else { continue };
        print!("{} ", a.0);
    }
}

fn by_ref() {
    for n in 7.. {
        {
            let ref a = d(n);
            print!("{} ", a.0);
        }
        let e = d(30);
        let a = &e;
        print!("{} ", a.0);
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for f in [borrowed_part, borrowed, guard, half_a_tuple, if_let, slice, round, by_ref] {
        let r = std::panic::catch_unwind(f);
        println!("{}", r.is_err());
    }
    for n in 5..8 {
        println!("{}", std::panic::catch_unwind(|| let_else(n)).is_err());
    }
}
