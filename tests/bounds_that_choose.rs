// A bound that only one impl can meet says what a type parameter is, also if it is a trait of std's.
use std::any::type_name;
#[derive(Clone, Default, Debug)]
struct Maybe<T>(T);
impl Copy for Maybe<u8> {}
#[derive(Default, Debug)]
struct Own<T>(T);
trait Mine { fn go(&self) -> &'static str { "went" } }
impl Mine for Own<i16> {}
trait Marker {}
impl Marker for Own<char> {}
#[derive(Default, Debug)]
struct Eq1<T>(T);
impl PartialEq for Eq1<i64> { fn eq(&self, _: &Self) -> bool { true } }
impl std::fmt::Display for Eq1<u16> { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "<{}>", self.0) } }
unsafe impl Send for Raw<u32> {}
struct Raw<T>(*const T);
impl<T> Default for Raw<T> { fn default() -> Self { Raw(std::ptr::null()) } }

fn is_copy<T: Copy>(_: T) { println!("{}", type_name::<T>()) }
fn is_mine<T: Mine>(x: T) { println!("{} {}", type_name::<T>(), x.go()) }
fn is_marked<T: Marker>(_: T) { println!("{}", type_name::<T>()) }
fn is_eq<T: PartialEq>(x: T, y: T) { println!("{} {}", type_name::<T>(), x == y) }
fn is_shown<T>(x: T) where T: std::fmt::Display { println!("{} {}", type_name::<T>(), x) }
fn is_sent<T: Send>(_: T) { println!("{}", type_name::<T>()) }
fn name_of<T>(_: &T) -> &'static str { type_name::<T>() }
fn main() {
    is_mine(Own::default());
    is_marked(Own::default());
    is_copy(Maybe::default());
    is_eq(Eq1::default(), Eq1::default());
    is_shown(Eq1::default());
    is_sent(Raw::default());
    let all = [Maybe::default(); 13];
    println!("{} {:?}", name_of(&all), all[0]);
}
