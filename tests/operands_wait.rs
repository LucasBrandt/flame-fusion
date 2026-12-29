// What a method was called on is dropped if an argument leaves before the call; closures called on the spot.
struct D(i32);

impl Drop for D {
    fn drop(&mut self) {
        print!("~{} ", self.0)
    }
}

fn make(yes: bool, n: i32) -> Option<D> {
    print!("+{n} ");
    yes.then(|| D(n))
}

fn early(yes: bool) -> Option<D> {
    let a = make(true, 1).unwrap_or(make(yes, 2)?);
    let b = make(false, 3).or(Some(make(yes, 4)?))?;
    let held = make(true, 5);
    let (c, d) = held.zip(Some(make(yes, 6)?))?;
    print!("{} {} {} {} ", a.0, b.0, c.0, d.0);
    Some(d)
}

fn panics(n: i32) -> i32 {
    let limit = |k: i32| if k > n { panic!("over") } else { k };
    make(true, 7).map_or(limit(3), |d| d.0) + make(true, 8).ok_or(limit(4)).map(|d| d.0).unwrap_or(0)
}

fn eat(a: D, b: D) {
    print!("eat {} {} ", a.0, b.0)
}

fn main() {
    std::panic::set_hook(Box::new(|_| print!("panic ")));
    for yes in [true, false] {
        println!("{}", early(yes).is_some());
    }
    for n in 2..5 {
        println!("{:?}", std::panic::catch_unwind(|| panics(n)).ok());
    }
    for yes in [true, false] {
        let d = D(10);
        eat(
            D(11),
            (move || {
                let q = if yes { D(12) } else { d };
                print!("called ");
                q
            })(),
        );
        println!();
    }
    let e = D(20);
    eat(D(21), (move || D(e.0 + 2))());
    println!("end");
}
