use std::pin::pin;
#[derive(Debug)] struct S(u32);
impl Drop for S { fn drop(&mut self) { println!("drop {}", self.0); } }
const fn temp(n: u32) -> S { S(n) }
struct W<T>(T);
fn main() {
    let x = &temp(1); x; println!("1");
    let x = &raw const *&temp(2); println!("2");
    let x = &temp(3) as &dyn Send; x; println!("3");
    let x = (&*&temp(4),); x; println!("4");
    let x = W(&temp(5)); x; println!("5");
    let x = Some(&temp(6)); x; println!("6");
    let x = { [Some(&temp(7))] }; x; println!("7");
    let x = const { &temp(8) }; x; println!("8");
    let x = unsafe { &temp(9) }; x; println!("9");
    let x = if true { &temp(10) } else { &temp(11) }; x; println!("10");
    let x = match () { _ => &temp(12) }; x; println!("12");
    let x = pin!(temp(13)); x; println!("13");
    let x = pin!({ &mut temp(14) }); x; println!("14");
    let x = format_args!("{:?}", temp(15)); x; println!("15");
    println!("end"); println!("--"); more(true, Some(1)); more(false, Some(2)); more(true, Some(3)); more(false, None);
}
static ST: &S = &temp(100);
const CO: &S = &temp(101);
fn f<'a>(s: &'a S) -> &'a S { s }
struct P(S, S);
impl Drop for W2 { fn drop(&mut self) { println!("w2"); } }
struct W2(S);
fn pair(n: u32) -> (S, S) { (S(n), S(n + 1)) }
#[test] fn t() {}
pub fn more(flag: bool, o: Option<u32>) {
    println!("{} {}", ST.0, CO.0);
    let x = f(const { &temp(20) }); println!("20 {}", x.0);
    let x = match o { Some(1) => &temp(21), Some(n) if n > 2 => &temp(22), Some(_) => { println!("in"); &temp(23) } None => &S(24) }; println!("m {}", x.0);
    let x = &pair(30).1; println!("30 {}", x.0);
    let x = &(&pair(32)).0; println!("32 {}", x.0);
    let x = if flag { match o { Some(_) => Some(&temp(40)), None => None } } else { Some(&temp(41)) }; println!("40 {}", x.is_some());
    let x = 'a: { if flag { break 'a &ST; } &&temp(50) }; println!("50 {}", x.0);
    let ref x = *&temp(60); println!("60 {}", x.0);
    let &ref x = &*&temp(61); println!("61 {}", x.0);
    let (x, y) = (&temp(62), if flag { &temp(63) } else { &temp(64) }); println!("62 {} {}", x.0, y.0);
    let x: &[&S] = &[&temp(70), &temp(71)]; println!("70 {}", x.len());
    let x = &W2(temp(72)).0; println!("72 {}", x.0);
    let x = [const { Some(&temp(80)) }; 2]; println!("80 {}", x.len());
    let x = &mut match o { None => temp(90), Some(_) => temp(91) }; x.0 += 1; println!("90 {}", x.0);
    let x = format_args!("{:?} {:?}", { &temp(95) }, temp(96)); println!("95");
    println!("end");
}
