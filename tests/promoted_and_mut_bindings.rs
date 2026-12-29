#[derive(Debug)] enum St<'a> { Linked { next: Option<&'a str>, n: i32 }, Buf(Vec<i32>, u8) }
macro_rules! a { ($x:expr) => { $x + 1 } } use a as b;
struct Table { run: fn(i32) -> i32, name: &'static str } struct Loud(i32); impl Drop for Loud { fn drop(&mut self) { println!("drop {}", self.0); } }
fn twice(x: i32) -> i32 { x * 2 } fn table() -> &'static Table { let t = &Table { run: twice, name: "t" }; t }
fn main() {
    let mut s = St::Linked { next: Some("a"), n: 1 };
    match &mut s { St::Linked { mut next, n } => { while let Some(x) = next { println!("{x}"); next = if x == "a" { Some("b") } else { None }; } *n += 1; } St::Buf(..) => {} }
    println!("{s:?}");
    let mut t = St::Buf(vec![1], 4);
    if let St::Buf(v, mut k) = &mut t { v.push(2); k += 1; println!("{k}"); } println!("{t:?}");
    let o = &(1, [2, 3]); let (mut x, mut y) = o; x += 1; y[0] = 9; println!("{x} {y:?} {o:?} {}", b!(4));
    let _l = Loud(3); println!("{} {}", (table().run)(4), table().name);
}
