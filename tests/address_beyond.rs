#[repr(C)] struct Big { a: i32, b: i32, c: [i32; 40] }
fn main() {
    let x = (1, 13);
    let p = &x as *const _ as *const (i32, i32, i32);
    println!("{}", unsafe { (*p).1 });
    let q = &raw const x as *const Big;
    println!("{}", unsafe { (*q).b });
    println!("{}", unsafe { (*q).c.len() });
    let r = &raw const x as *const [i32; 9];
    println!("{}", unsafe { (*r)[1] });
}
