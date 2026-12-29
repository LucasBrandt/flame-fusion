fn f(x: i32) -> &'static str { match x { ..-7 => "low", -7..=-1 => "neg", 0 => "zero", y @ ..5 => if y == 1 { "one" } else { "few" }, 5.. => "many" } }
fn g(x: u8) -> u32 { match x { 1 => { 1u32 }.pow(2) + 1, 2 => if x > 1 { 7u32 } else { 8 }.pow(2), 3 => loop { break 4 } 4 => unsafe { 5 } _ => match x { 9 => 9, _ => 0 } } }
struct W<T>(T);
fn main() {
    for x in [-9, -7, -1, 0, 1, 4, 5] { print!("{} ", f(x)); } println!();
    for x in [1, 2, 3, 4, 9, 5] { print!("{} ", g(x)); } println!();
    let k = |x: i32|move |y: i32| x * y; println!("{}", k(3)(4)); let z = |_||a, b| a + b; println!("{}", z(())(1, 2));
    let mut w = W(1); { print!("l "); &mut w }.0 += { print!("r "); 4 }; println!("{}", w.0);
    let r = &..3; println!("{:?} {:?}", r, &&(1..=2)); let n = 'a: loop { while break 'a 3 {} }; println!("{n}");
    let v = loop { if true { break } else { return } }; println!("{v:?}"); if (return) {}
}
