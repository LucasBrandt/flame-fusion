fn f() -> i32 { let a = 1; { }; a }
fn g() { let a = 1; { } }
fn main() {
    println!("{:?}", { let a = 1; { } });
    let x = { let a = 1; { } }; println!("{:?}", x);
    let y = if x == () { let a = 1; { } } else { let b = 2; { { } } }; println!("{:?} {:?} {}", y, g(), f());
    let z = Some(()).map(|_| { let a = 1; { } }); println!("{z:?}");
    let z = Some(()).map(|_| { let a = 1; { { } } }); println!("{z:?}");
    let z = Some(()).map(|_| { let a = 1; if a == 1 { } }); println!("{z:?}");
    let z = Some(()).map(|_| { let a = 1; if a == 1 { } else { } }); println!("{z:?}");
    let z = Some(()).map(|_| { let a = 1; match a { 1 => {}, _ => {} } }); println!("{z:?}");
    let z = Some(()).map(|_| { let a = 1; loop { break; } }); println!("{z:?}");
    let z = Some(()).map(|_| { let a = 1; for i in 0..3 { } }); println!("{z:?}");
    let z = Some(()).map(|_| { let mut a = 1; while a < 3 { a += 1; } }); println!("{z:?}");
    let z = Some(()).map(|_| { let mut a = 1; a = 5 }); println!("{z:?}");
    let z = Some(()).map(|_| { let mut a = 1; a += 5 }); println!("{z:?}");
    let z = Some(()).map(|_| { let mut a = 1; unsafe { } }); println!("{z:?}");
    let z = Some(()).map(|_| { let mut a = 1; 'a: { } }); println!("{z:?}");
    let z = Some(()).map(|_| { let mut a = 1; 'a: { break 'a } }); println!("{z:?}");
}
