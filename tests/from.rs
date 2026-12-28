// From and TryFrom between a program's own types and std's, next to the conversions std has.
#[derive(Clone, Copy)]
struct C(u8);
impl From<C> for u32 { fn from(c: C) -> u32 { c.0 as u32 * 100 } }
impl From<C> for String { fn from(c: C) -> String { format!("C{}", c.0) } }
impl From<C> for f64 { fn from(c: C) -> f64 { c.0 as f64 / 2.0 } }
impl From<&C> for char { fn from(c: &C) -> char { (b'a' + c.0) as char } }
impl TryFrom<C> for u8 { type Error = String; fn try_from(c: C) -> Result<u8, String> { if c.0 > 5 { Err("big".into()) } else { Ok(c.0) } } }
impl From<C> for Vec<u8> { fn from(c: C) -> Vec<u8> { vec![c.0; 2] } }
impl From<C> for (u8, u8) { fn from(c: C) -> (u8, u8) { (c.0, 1) } }
fn main() {
    let c = C(3);
    println!("{} {} {} {}", u32::from(c), u32::from(5u8), u32::from('a'), u32::from(true));
    println!("{} {} {} {}", String::from(c), String::from("x"), String::from('y'), { let s: String = c.into(); s });
    println!("{} {} {}", f64::from(c), f64::from(3), f64::from(1.5f32));
    println!("{} {}", char::from(&c), char::from(66u8));
    println!("{:?} {:?} {:?} {:?}", u8::try_from(c), u8::try_from(C(9)), u8::try_from(300), u8::try_from('a'));
    println!("{:?} {:?} {:?}", Vec::from(c), Vec::from([1u8, 2]), Vec::<u8>::from("hi"));
    println!("{:?} {}", <(u8, u8)>::from(c), u64::from(7u32));
    let r: Result<u8, _> = c.try_into(); println!("{r:?}");
    let x: u32 = c.into(); let y: u32 = 5u16.into(); println!("{x} {y}");
}
