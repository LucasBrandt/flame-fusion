// `x as _`, where that turns out to be a trait object.
#![allow(warnings)]
use std::any::Any;
use std::fmt::Debug;
use std::rc::Rc;
trait Who {
    fn me(&self) -> String;
}
impl Who for u8 {
    fn me(&self) -> String {
        "a u8".into()
    }
}
macro_rules! l {
    ($e:expr) => {
        println!("{}", $e)
    };
}
fn i1() {
    let r: Option<Box<dyn Who>> = Some(1u8).map(|x| Box::new(x) as _);
    println!("{}", r.unwrap().me());
}

fn i2() {
    let r: Option<Box<dyn Any>> = Some(1u8).map(|x| Box::new(x) as _);
    println!("{}", r.unwrap().is::<u8>());
}

fn i3() {
    let r: Vec<Rc<dyn Any>> = [1u8].iter().map(|x| Rc::new(*x) as _).collect();
    println!("{}", r[0].is::<u8>());
}

fn i4() {
    let r: Vec<&dyn Any> = [&1u8].iter().map(|x| *x as _).collect();
    println!("{}", r[0].is::<u8>());
}

fn i5() {
    let r: Vec<u64> = [1u8, 2].iter().map(|x| *x as _).collect();
    println!("{:?}", r);
    let y: u8 = 300i32 as _;
    l!(y);
    let z: f64 = 3 as _;
    println!("{:?}", z);
}

fn main() {
    println!("-- i1");
    i1();
    println!("-- i2");
    i2();
    println!("-- i3");
    i3();
    println!("-- i4");
    i4();
    println!("-- i5");
    i5();
}
