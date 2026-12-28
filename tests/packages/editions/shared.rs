struct D(&'static str);

impl Drop for D {
    fn drop(&mut self) {
        print!("-{} ", self.0);
    }
}

impl D {
    fn some(&self) -> Option<usize> {
        print!("{}? ", self.0);
        Some(self.0.len())
    }

    fn none(&self) -> Option<usize> {
        None
    }
}

fn name<T>(_: T) -> &'static str {
    std::any::type_name::<T>()
}

fn arrays() {
    for x in [1u8].into_iter() {
        print!("{} ", name(x));
    }
    let boxed: Box<[u8]> = vec![1].into();
    for x in boxed.into_iter() {
        print!("{} ", name(x));
    }
    for x in <[u8; 1] as IntoIterator>::into_iter([1]) {
        print!("{} ", name(x));
    }
    for x in [1u8] {
        print!("{} ", name(x));
    }
    println!("{}", name([2u16].into_iter().next().unwrap()));
}

fn captures() {
    let pair = (D("left"), D("right"));
    {
        let f = move || {
            let _l = &pair.0;
            print!("in ");
        };
        f();
        print!("called ");
    }
    println!("after");
    let pair = (D("a"), D("b"));
    let f = move || {
        let _ = &pair;
        let _x = &pair.1;
    };
    drop(f);
    println!("end");
}

fn tail() -> usize {
    let _local = D("local");
    D("temp").some().unwrap()
}

fn tail_block() {
    let n = {
        let _inner = D("inner");
        D("tail").some().map(|n| n + 1).unwrap()
    };
    print!("{} ", n);
}

fn scrutinee() {
    if let Some(n) = D("cond").none() {
        print!("{} ", n);
    } else {
        print!("else ");
    }
    if let Some(n) = D("yes").some() {
        print!("{} ", n);
    }
    match D("match").none() {
        Some(_) => {}
        None => print!("none "),
    }
    while let Some(_) = D("while").none() {}
}

pub fn run() {
    arrays();
    captures();
    println!();
    println!("{}", tail());
    tail_block();
    println!();
    scrutinee();
    println!();
}
