use std::panic::catch_unwind as c;
fn main() {
    let mut r = ('\u{10fffe}'..).into_iter(); println!("{:?}", r.next()); println!("{:?}", c(move || r.next()).is_err());
    println!("{:?}", c(|| ('\u{10fffe}'..).take(2).collect::<Vec<_>>()).is_err());
    println!("{:?}", c(|| ('\u{10fffe}'..).nth(1)).is_err());
    println!("{:?}", c(|| ('\u{10fffe}'..).nth(7)).is_err());
    println!("{:?}", c(|| { for x in '\u{10fffe}'.. { println!("{x:?}"); } }).is_err());
    println!("{:?}", c(|| ('\u{10fffe}'..).skip(1).next()).is_err());
    println!("{:?}", c(|| ('\u{10fffe}'..).zip(0..2).count()).is_err());
    let mut r = std::range::RangeFrom::from('\u{10fffe}'..).into_iter(); println!("{:?}", r.next()); println!("{:?}", r.next()); println!("{:?}", c(move || r.next()).is_err());
}
