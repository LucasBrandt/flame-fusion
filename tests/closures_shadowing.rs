// A closure takes along what it moves; a variable of its own with the same name is not that.
struct D(i32);

impl Drop for D {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

enum Either {
    Left(D),
    Right(i32, D),
}

fn made(a: i32, d: &D) -> Result<D, String> {
    Ok(D(a + d.0))
}

fn all() -> Result<i32, String> {
    let item = D(1);
    let list = [10, 20]
        .iter()
        .map(|v| {
            let item = made(*v, &item)?;
            Ok((v, item))
        })
        .collect::<Result<Vec<_>, String>>()?;
    println!("{} {}", item.0, list.len());
    Ok(list[1].1.0)
}

fn both() {
    let item = D(2);
    let keep = |other: D| {
        let _first = item;
        let item = other;
        item
    };
    println!("kept {}", keep(D(3)).0);
}

fn nested() {
    let item = D(4);
    let outer = || {
        let inner = |item: D| item;
        inner(D(item.0 + 1)).0
    };
    println!("{} {}", outer(), outer());
    println!("still {}", item.0);
}

fn alternatives(e: Either) {
    let (Either::Left(d) | Either::Right(_, d)) = e;
    let eat = || drop(d);
    println!("not yet");
    eat();
    println!("eaten");
}

fn main() {
    println!("{:?}", all());
    both();
    nested();
    alternatives(Either::Right(1, D(7)));
    alternatives(Either::Left(D(8)));
}
