// refused: here both are the same object
use std::fmt::{self, *};
struct Dog(i32);
impl Display for &Dog { fn fmt(&self, f: &mut Formatter) -> fmt::Result { write!(f, "ref {}", self.0) } }
impl Display for &mut Dog { fn fmt(&self, f: &mut Formatter) -> fmt::Result { write!(f, "mut {}", self.0) } }
impl Debug for &Dog { fn fmt(&self, f: &mut Formatter) -> fmt::Result { write!(f, "Ref{}", self.0) } }
impl Debug for &mut Dog { fn fmt(&self, f: &mut Formatter) -> fmt::Result { write!(f, "Mut{}", self.0) } }
impl Debug for Box<Dog> { fn fmt(&self, f: &mut Formatter) -> fmt::Result { write!(f, "Box{}", self.0) } }
fn main() {
    let mut a = Dog(1);
    println!("{} {:?}", &a, &a);
    println!("{}", &mut a); println!("{:?}", &mut a);
    println!("{:?}", Some(&a));
    println!("{:?}", Some(&mut a));
    println!("{:?}", vec![Box::new(a)]);
}
