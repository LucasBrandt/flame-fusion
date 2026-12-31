// The type's own methods called like those of std's traits: a `T: Clone` does not have them, and `x.into()` is not `(&x).into()`.
use std::hash::{Hash, Hasher};
use std::fmt::{self, Display, Debug};
use std::borrow::Borrow;
#[derive(Debug)]
struct Loud(i32);
impl Loud {
    fn eq(&self, _: &Loud) -> bool { false }
    fn ne(&self, _: &Loud) -> bool { false }
    fn clone(&self) -> &'static str { "own clone" }
    fn cmp(&self, _: &Loud) -> i8 { 9 }
    fn partial_cmp(&self, _: &Loud) -> i8 { 8 }
    fn lt(&self, _: &Loud) -> i8 { 7 }
    fn max(&self, _: Loud) -> i8 { 6 }
    fn hash<H>(&self, _: &mut H) { println!("own hash") }
    fn to_string(&self) -> &'static str { "own to_string" }
    fn to_owned(&self) -> &'static str { "own to_owned" }
    fn as_ref(&self) -> &'static str { "own as_ref" }
    fn borrow(&self) -> &'static str { "own borrow" }
    fn next(&mut self) -> &'static str { "own next" }
    fn map(&self) -> &'static str { "own map" }
    fn default() -> &'static str { "own default" }
    fn from(_: i32) -> &'static str { "own from" }
    fn deref(&self) -> &'static str { "own deref" }
    fn add(&self, _: i32) -> &'static str { "own add" }
    fn name(&self) -> &'static str { "own name" }
}
impl PartialEq for Loud { fn eq(&self, o: &Loud) -> bool { self.0 == o.0 } }
impl Eq for Loud {}
impl PartialOrd for Loud { fn partial_cmp(&self, o: &Loud) -> Option<std::cmp::Ordering> { Some(Ord::cmp(self, o)) } }
impl Ord for Loud { fn cmp(&self, o: &Loud) -> std::cmp::Ordering { self.0.cmp(&o.0) } }
impl Clone for Loud { fn clone(&self) -> Loud { Loud(self.0 + 1) } }
impl Display for Loud { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "<{}>", self.0) } }
impl Hash for Loud { fn hash<H: Hasher>(&self, h: &mut H) { println!("std hash"); self.0.hash(h) } }
impl AsRef<i32> for Loud { fn as_ref(&self) -> &i32 { &self.0 } }
struct Count(i32); impl Count { fn next(&self) -> i8 { 1 } fn map(&self) -> i8 { 2 } fn count(&self) -> i8 { 3 } }
impl Iterator for Count { type Item = i32; fn next(&mut self) -> Option<i32> { self.0 += 1; if self.0 < 6 { Some(self.0) } else { None } } }
impl Default for Loud { fn default() -> Loud { Loud(-1) } }
impl From<i32> for Loud { fn from(n: i32) -> Loud { Loud(n * 10) } }
impl std::ops::Deref for Loud { type Target = i32; fn deref(&self) -> &i32 { &self.0 } }
impl std::ops::Add<i32> for Loud { type Output = Loud; fn add(self, n: i32) -> Loud { Loud(self.0 + n) } }
trait Named { fn name(&self) -> &'static str { "trait name" } fn again(&self) -> String where Self: Clone + Debug { format!("{:?} {}", self.clone(), self.name()) } }
impl Named for Loud {}
fn eqs<T: Ord>(a: &T, b: T) -> String { format!("{} {} {:?} {:?} {}", a.eq(&b), a.ne(&b), a.cmp(&b), a.partial_cmp(&b), a.lt(&b)) }
fn most<T: Ord>(a: T, b: T) -> T { a.max(b) }
fn text<T: Display>(t: T) -> String { t.to_string() }
fn dup<T: Clone>(t: &T) -> T { t.clone() }
fn owned<T: Clone>(t: &T) -> T { t.to_owned() }
fn num<T: AsRef<i32>>(t: &T) -> i32 { *t.as_ref() }
fn sums<T: Iterator<Item = i32>>(mut t: T) -> (Option<i32>, Vec<i32>) { (t.next(), t.map(|x| x * 2).collect()) }
fn hashed<T: Hash>(t: &T) { t.hash(&mut std::collections::hash_map::DefaultHasher::new()) }
fn made<T: Default + From<i32> + Debug>() -> String { format!("{:?} {:?}", T::default(), T::from(4)) }
fn through<T: std::ops::Deref<Target = i32>>(t: T) -> i32 { *t.deref() + *t }
fn plus<T: std::ops::Add<i32>>(t: T) -> T::Output { t.add(5) }
fn named<T: Named>(t: &T) -> &'static str { t.name() }
fn opaque() -> impl Named + Clone + Debug { Loud(40) }
struct Wide(i32);
impl Wide {
    fn into(&self) -> i32 { -1 }
    fn clamp(&self, _: i32, _: i32) -> i32 { -2 }
}
impl From<Wide> for i32 { fn from(w: Wide) -> i32 { w.0 } }
struct Holder<T> { t: T, list: Vec<T> }
impl<T: Clone + Named> Holder<T> { fn both(&self) -> (T, Option<T>, &'static str) { (self.t.clone(), self.list.first().map(|x| x.clone()), self.list[0].name()) } }
fn main() {
    println!("{}", eqs(&Loud(1), Loud(1)));
    println!("{:?} {}", most(Loud(1), Loud(2)), text(Loud(5)));
    println!("{:?} {:?} {}", dup(&Loud(1)), owned(&Loud(1)), num(&Loud(4)));
    println!("{:?}", sums(Count(2)));
    hashed(&Loud(1));
    println!("{} {} {:?}", made::<Loud>(), through(Loud(3)), plus(Loud(3)));
    println!("{} {} {}", named(&Loud(1)), Loud(1).name(), Loud(1).again());
    println!("{:?} {}", opaque().clone(), opaque().name());
    println!("{:?}", Holder { t: Loud(1), list: vec![Loud(5)] }.both());
    let w: i32 = Wide(4).into();
    println!("{} {} {}", w, Wide(4).clamp(1, 2), (&Wide(4)).into());
    let l = Loud(3);
    println!("{} {} {} {} {}", l.eq(&Loud(3)), l.ne(&Loud(3)), l.cmp(&Loud(3)), l.partial_cmp(&Loud(3)), l.lt(&Loud(3)));
    println!("{} {} {} {} {}", l.clone(), l.to_string(), l.to_owned(), l.as_ref(), l.borrow());
    println!("{} {} {} {} {}", l.map(), l.deref(), l.add(1), Loud::default(), Loud::from(1));
    let c = Count(1); println!("{} {}", c.next(), c.count());
    println!("{:?}", Loud(1).max(Loud(2)));
    let v: Vec<Loud> = [Loud(3), Loud(1)].to_vec();
    println!("{:?} {:?}", v, v.iter().max());
}
