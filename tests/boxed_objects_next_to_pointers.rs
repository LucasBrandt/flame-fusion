// With a pointer to an object somewhere, references to one in a Box are still that object.
trait Who { fn me(&self) -> String; }
impl Who for u8 { fn me(&self) -> String { "a u8".into() } }
impl<T: Who + ?Sized> Who for Box<T> { fn me(&self) -> String { format!("Box of {}", (**self).me()) } }
fn main() {
    let o: Option<Box<dyn Who>> = Some(Box::new(1u8));
    println!("{}", o.as_ref().unwrap().me());
    let p: Option<Box<u8>> = Some(Box::new(1u8));
    println!("{}", p.as_ref().unwrap().me());
    let s = &2u8 as &dyn Who as *const dyn Who;
    println!("{}", unsafe { (*s).me() });
    let v: Vec<Box<dyn Who>> = vec![Box::new(1u8)];
    println!("{}", v[0].me());
    println!("{}", v.iter().next().unwrap().me());
    let r = &v[0];
    println!("{}", r.me());
}
