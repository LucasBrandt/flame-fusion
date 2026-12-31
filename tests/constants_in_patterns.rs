// Constants in patterns say what type is matched, and a constant of a trait is that of the type matched.
const LIMIT: u8 = 200;
struct Lim;
impl Lim { const TOP: i8 = 100; }
fn n<T: From<u8>>(x: u8) -> T { T::from(x) }
fn main() {
    traits();
    match n(100) { LIMIT => println!("limit"), x => println!("{:?}", u8::wrapping_add(x, 200)) }
    let y = "77".parse().unwrap();
    match y { Lim::TOP => println!("top"), x => println!("{:?} {}", x, std::mem::size_of_val(&x)) }
    let y = "300".parse();
    match y { Ok(LIMIT) => println!("top"), Ok(x) => println!("{:?}", x), Err(_) => println!("err") }
}
trait Zero { const ZERO: Self; const TOP: Self; fn low() -> Self; }
impl Zero for i32 { const ZERO: i32 = 0; const TOP: i32 = 9; fn low() -> i32 { -4 } }
impl Zero for u8 { const ZERO: u8 = 1; const TOP: u8 = 200; fn low() -> u8 { 2 } }
fn kind(n: i32) -> &'static str { match n { Zero::ZERO => "zero", Zero::ZERO..=Zero::TOP => "small", _ => "other" } }
fn byte(n: u8) -> &'static str { match n { Zero::ZERO => "zero", 5..=Zero::TOP => "small", _ => "other" } }
fn traits() {
    println!("{} {} {}", kind(0), kind(3), kind(10));
    println!("{} {} {}", byte(1), byte(200), byte(3));
    let x: u8 = Zero::low();
    println!("{} {}", x, x.wrapping_add(Zero::ZERO));
    match 1 { Zero::ZERO..=1 => println!("in"), _ => println!("out") }
}
