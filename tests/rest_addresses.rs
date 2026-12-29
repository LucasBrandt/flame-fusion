fn first(x: &[u8]) -> *const u8 { &x[0] }
fn main() {
    let x = [1u8, 2, 3, 4];
    match x { [_, ref y @ ..] => println!("{}", &x[1] as *const u8 == &y[0]) }
    match &x { [_, y @ .., _] => println!("{} {}", &x[1] as *const u8 == &y[0], &x[2] as *const u8 == &y[1]) }
    if let [a, y @ ..] = &x[1..] { println!("{} {}", &x[1] as *const u8 == a, &x[2] as *const u8 == first(y)); }
    let v = vec![1u8, 2, 3];
    if let [_, y @ ..] = &v[..] { println!("{}", std::ptr::eq(&v[1], &y[0])); println!("{}", std::ptr::eq(&v[1..], y)); }
    let mut z = [1u8, 2, 3];
    if let [_, y @ ..] = &mut z { y[0] = 7; let p: *mut u8 = &mut y[1]; unsafe { *p = 9; } }
    println!("{:?}", z);
    let x = [(), ()];
    match x { [_, ref y @ ..] => assert_eq!(&x[1] as *const (), &y[0] as *const ()) }
}
