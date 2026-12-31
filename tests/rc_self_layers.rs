// Methods that take an `Rc<Self>` or the like, where Self is itself behind a pointer.
use std::ops::Sub;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;

trait Named {
    fn name(&self) -> String;
    fn shared(self: Rc<Self>) -> String {
        format!("default {}", self.name())
    }
    fn boxed(self: Box<Self>) -> String;
    fn atomic(self: Arc<Self>) -> String;
    fn pinned(self: Pin<&Self>) -> String;
    fn counted(self: &Rc<Self>) -> String;
}

macro_rules! named {
    ($([$($g:tt)*] $t:ty, $n:literal;)*) => {$(
        impl<$($g)*> Named for $t {
            fn name(&self) -> String { $n.to_string() }
            fn shared(self: Rc<Self>) -> String { format!("shared {} {}", self.name(), Rc::strong_count(&self)) }
            fn boxed(self: Box<Self>) -> String { format!("boxed {}", self.name()) }
            fn atomic(self: Arc<Self>) -> String { format!("atomic {}", self.name()) }
            fn pinned(self: Pin<&Self>) -> String { format!("pinned {}", self.name()) }
            fn counted(self: &Rc<Self>) -> String { format!("counted {}", self.name()) }
        }
    )*};
}
struct Point(i32);
named! {
    [T: Named] &Rc<T>, "&Rc";
    [T: Named] Rc<T>, "Rc";
    [T: Named] Arc<T>, "Arc";
    [T: Named] Box<T>, "Box";
    [T: Named] &mut T, "&mut";
    [T: Named] Vec<T>, "Vec";
    [] Point, "Point";
    [] String, "String";
}
impl Named for u8 {
    fn name(&self) -> String { format!("u8 {self}") }
    fn boxed(self: Box<Self>) -> String { "boxed u8".to_string() }
    fn atomic(self: Arc<Self>) -> String { "atomic u8".to_string() }
    fn pinned(self: Pin<&Self>) -> String { "pinned u8".to_string() }
    fn counted(self: &Rc<Self>) -> String { "counted u8".to_string() }
}

fn all<T: Named + Unpin>(make: impl Fn() -> T) {
    let kept = make();
    println!("{} | {} | {} | {} | {}", Rc::new(make()).shared(), Box::new(make()).boxed(), Arc::new(make()).atomic(), Pin::new(&kept).pinned(), Rc::new(make()).counted());
    println!("{} | {}", Named::shared(Rc::new(make())), T::counted(&Rc::new(make())));
}

// An operator by its path, on a type whose bounds are only met by what std says of an array.
#[derive(Debug, PartialEq)]
struct Pair<T, U> { a: T, b: U }
trait Make { fn make(n: i32) -> Self; }
impl<const N: usize> Make for [i32; N] { fn make(n: i32) -> Self { [n; N] } }
impl PartialEq<Pair<i32, char>> for i32 { fn eq(&self, o: &Pair<i32, char>) -> bool { *self == o.a } }
impl<T: PartialEq, U> Sub<U> for Pair<T, U> { type Output = bool; fn sub(self, o: U) -> bool { drop(o); self.a == self.a } }

fn main() {
    let r = Rc::new(2u8);
    all(|| &r);
    all(|| Rc::new(3u8));
    all(|| Rc::new(Rc::new(3u8)));
    all(|| Arc::new(Point(1)));
    all(|| Box::new(4u8));
    all(|| vec![5u8]);
    all(|| Point(6));
    all(|| 7u8);
    all(|| "text".to_string());
    println!("{} {}", Rc::new(&r).shared(), Rc::new(Rc::new(1u8)).shared());
    let mut n = 8u8;
    println!("{}", Rc::new(&mut n).shared());
    println!("{}", Box::new(&mut n).boxed());
    println!("{}", Sub::sub(Pair { a: <[i32; 2]>::make(5), b: 'x' }, 'y'));
    println!("{} {}", 3 == Pair { a: 3, b: 'x' }, Pair { a: [1], b: 2 } - 3);
}
