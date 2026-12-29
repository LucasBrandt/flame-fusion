//# yoke = { version = "0.8", features = ["derive"] }
use std::borrow::Cow;
use std::rc::Rc;
use yoke::{Yoke, Yokeable};
#[derive(Yokeable, Debug)]
struct Bar<'a> { s: Cow<'a, str>, n: u8 }
fn main() {
    let rc: Rc<[u8]> = Rc::from(*b"\x05hello");
    let y: Yoke<Bar<'static>, Rc<[u8]>> = Yoke::attach_to_cart(rc.clone(), |d: &[u8]| Bar { s: String::from_utf8_lossy(&d[1..]), n: d[0] });
    println!("{:?} {}", y.get(), Rc::strong_count(&rc));
    let mut z: Yoke<Cow<'static, str>, Rc<[u8]>> = y.map_project(|b, _| b.s);
    println!("{}", z.get());
    z.with_mut(|c: &mut Cow<'_, str>| c.to_mut().push('!'));
    println!("{} {:?}", z.get(), z.backing_cart().len());
    drop(z);
    println!("{}", Rc::strong_count(&rc));
}
