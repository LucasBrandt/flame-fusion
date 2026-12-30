// What `if let .. && ..` makes and takes, and when it lets go of it: at the end of the branch,
// or before the `else`, last first.
mod given_up;
mod whole;

struct L(u32);

impl Drop for L {
    fn drop(&mut self) {
        print!("d{} ", self.0);
    }
}

impl L {
    fn when(&self, yes: bool) -> Option<&L> {
        print!("w{} ", self.0);
        if yes { Some(self) } else { None }
    }
}

fn some(n: u32) -> Option<L> {
    Some(L(n))
}

fn chain(yes: bool) {
    if let Some(a) = some(1)
        && let b = L(2)
        && let Some(c) = L(3).when(true)
        && a.0 + b.0 == c.0
        && let Some(_) = L(4).when(yes)
    {
        print!("then ");
    } else {
        print!("else ");
    }
    println!("end");
}

fn guard(n: u32) {
    match (L(n), L(20)) {
        (x, _) if let Some(y) = L(5).when(x.0 == 1) && y.0 > 4 => print!("{} ", x.0),
        (x, y) if let z = L(6) && let Some(_) = z.when(true) && x.0 == 2 => print!("{} ", y.0),
        (_, y) if L(7).when(true).is_some() => print!("{} ", y.0),
        _ => {}
    }
    println!("end");
}

fn asks(n: &mut u32) -> bool {
    *n += 1;
    print!("asked ");
    *n > 2
}

fn main() {
    chain(true);
    chain(false);
    (1..4).for_each(guard);
    let mut n = 0;
    match 5 {
        _ | 5 if asks(&mut n) => println!("never"),
        1..=9 | 5 if asks(&mut n) => println!("{n}"),
        _ => println!("nobody"),
    }
    let mut left = vec![1, 2, 3];
    while let Some(x) = left.pop().map(L)
        && x.0 > 1
    {
        print!("{} ", x.0);
    }
    println!("{}", left.len());
    let moved = L(8);
    if let m = moved && m.0 == 0 {
        print!("zero ");
    }
    println!("end");
    whole::run();
    given_up::run();
}
