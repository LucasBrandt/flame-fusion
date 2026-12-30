// refused: a pattern takes all of a variable that somebody has the address of, and then something else comes there
struct S(i32, String);

fn main() {
    let mut x = S(1, "a".to_string());
    let p = &raw const x;
    let y = match x {
        z if z.0 > 0 => z,
        z => S(2, z.1),
    };
    x = S(3, "b".to_string());
    println!("{} {} {}", unsafe { (*p).0 }, x.0 + y.0, y.1);
}
