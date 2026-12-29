// Which of several methods with one name: by value, then by reference, then by unique reference, and
// at each step the type's own first.
trait ByRef { fn go(&self) -> &'static str; }
trait ByMut { fn go(&mut self) -> &'static str; }
trait ByVal { fn go(self) -> &'static str; }
macro_rules! has {
    ($t:ident own_mut) => { impl $t { fn go(&mut self) -> &'static str { "own mut" } } };
    ($t:ident own_val) => { impl $t { fn go(self) -> &'static str { "own val" } } };
    ($t:ident by_ref) => { impl ByRef for $t { fn go(&self) -> &'static str { "ref" } } };
    ($t:ident by_mut) => { impl ByMut for $t { fn go(&mut self) -> &'static str { "mut" } } };
    ($t:ident val_ref) => { impl ByVal for &$t { fn go(self) -> &'static str { "val of &" } } };
    ($t:ident val_mut) => { impl ByVal for &mut $t { fn go(self) -> &'static str { "val of &mut" } } };
}
macro_rules! all {
    ($($t:ident: $($k:ident)*;)*) => { $(struct $t; $(has!($t $k);)*)* fn main() { $({
        let mut x = $t; print!("{}: {}", stringify!($t), x.go());
        let r = &mut $t; print!(", {}", r.go());
        let r = &mut $t; print!(", {}", (*r).go());
        let mut b = Box::new($t); println!(", {}", b.go());
    })* readers(); slices(); } };
}
#[derive(Clone, Copy)] struct K;
impl K { fn go(self) -> &'static str { "own val" } }
impl ByRef for K { fn go(&self) -> &'static str { "ref" } }
impl ByMut for K { fn go(&mut self) -> &'static str { "mut" } }
all! {
    A: own_mut by_ref; B: own_mut by_mut; C: by_ref by_mut; D: own_mut val_ref; E: own_mut val_mut;
    G: val_ref val_mut; H: own_mut val_ref val_mut; I: own_mut by_ref by_mut val_mut;
    J: by_mut val_ref;
}
fn readers() { let mut k = K; println!("{} {} {} {}", k.go(), (&k).go(), (&mut k).go(), (&&k).go()); }
trait Name { fn name(&self) -> String; }
impl Name for [u8] { fn name(&self) -> String { format!("slice of {}", self.len()) } }
impl Name for Vec<u8> { fn name(&self) -> String { format!("vec of {}", self.len()) } }
impl Name for &[u8] { fn name(&self) -> String { format!("ref of {}", self.len()) } }
impl<const N: usize> Name for [u8; N] { fn name(&self) -> String { format!("array of {N}") } }
fn slices() { let v = vec![1u8, 2]; println!("{}, {}, {}, {}", v.name(), v[..].name(), [1u8].name(), (&v[1..]).name()); let s = &v[..]; println!("{}", s.name()); }
