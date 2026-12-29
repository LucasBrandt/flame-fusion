// Assertions drop what they make on the way before the statement around them goes on.
struct M<'a>(&'a mut u32); impl Drop for M<'_> { fn drop(&mut self) { *self.0 += 100; print!("d "); } }
fn one(b: bool) -> i32 { match b { true => assert_eq!(*M(&mut 0).0, 0), false => assert!(*M(&mut 0).0 == 0) } 5 }
fn main() {
    let mut v = 0;
    let t = (assert_eq!(*M(&mut v).0, 0), std::mem::take(&mut v)); println!("{:?} {}", t, v);
    let t = (assert!(*M(&mut v).0 == 0), std::mem::take(&mut v)); println!("{:?} {}", t, v);
    let t = (assert_ne!(*M(&mut v).0, 1, "m"), std::mem::take(&mut v)); println!("{:?} {}", t, v);
    let t = (debug_assert_eq!(*M(&mut v).0, 0, "m{}", 1), std::mem::take(&mut v)); println!("{:?} {}", t, v);
    let t = (matches!(*M(&mut v).0, 0), 1); println!("{:?} {}", t, v); println!("{}", one(true) + one(false));
    println!("{}", format!("{}", *M(&mut v).0) + "x"); println!("{}", v);
}
