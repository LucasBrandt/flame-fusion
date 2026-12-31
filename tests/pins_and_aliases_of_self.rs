use std::pin::Pin;
use std::rc::Rc;
// Pins in pins, and types behind an alias, as what `self` is.
#[derive(Debug, Clone)]
struct Foo(u8);
type Alias<T> = Pin<T>;
type Shared<T> = Rc<T>;
type Lent<'a, T> = &'a T;
type Changed<'a, T> = &'a mut T;
impl Foo {
    fn thrice(self: Pin<Pin<Pin<&Self>>>) -> Pin<Pin<Pin<&Self>>> { println!("{}", self.0); self }
    fn twice(self: Pin<Pin<&mut Self>>) -> u8 { let me = Pin::into_inner(self).get_mut(); me.0 += 1; me.0 }
    fn bar<'a>(self: Alias<&Self>, _arg: &'a ()) -> Alias<&Self> { println!("{}", self.0); self }
    fn shared(self: Shared<Self>) -> usize { Rc::strong_count(&self) }
    fn lent(self: Lent<Self>) -> u8 { self.0 }
    fn changed(self: Changed<Self>) -> u8 { self.0 += 2; self.0 }
    fn in_box(self: Pin<Box<Self>>) -> u8 { self.0 }
}
trait Name { fn name(self: Pin<Pin<&Self>>) -> String; }
impl Name for u8 { fn name(self: Pin<Pin<&Self>>) -> String { format!("{}!", *self) } }
impl Name for Foo { fn name(self: Pin<Pin<&Self>>) -> String { format!("{}?", self.0) } }
fn main() {
    let mut foo = Foo(4);
    println!("{:?}", Pin::new(Pin::new(Pin::new(&foo))).thrice());
    println!("{}", Pin::new(Pin::new(&mut foo)).twice());
    println!("{:?}", Pin::new(&foo).bar(&()));
    let r = Rc::new(foo.clone());
    println!("{} {}", r.clone().shared(), r.lent());
    println!("{} {}", foo.changed(), foo.lent());
    println!("{}", Box::pin(foo.clone()).in_box());
    println!("{} {}", Pin::new(Pin::new(&7u8)).name(), Pin::new(Pin::new(&foo)).name());
}
