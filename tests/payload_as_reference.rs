// A panic payload asked for a reference.
use std::panic::*;
fn main() {
    set_hook(Box::new(|_| {}));
    let r = catch_unwind(|| { if true { panic!("test"); } });
    match r { Err(ref p) if p.downcast_ref() == Some(&"test") => println!("yes"), Err(_) => println!("other"), Ok(()) => println!("ok") }
    let r = catch_unwind(|| { if true { panic!("test"); } });
    if let Err(p) = r { let s: Option<&&str> = p.downcast_ref(); println!("{s:?} {}", s == Some(&"test")); }
    let a = [1, 2]; let x: Option<&i32> = a.get(0); println!("{}", x == Some(&1));
}
