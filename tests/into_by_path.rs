mod private { pub use std::convert::Into; pub use std::clone::Clone; } #[derive(Clone)] struct E(String); impl From<E> for String { fn from(e: E) -> String { e.0 } }
trait Ser { fn ser(&self) -> usize; } impl Ser for String { fn ser(&self) -> usize { self.len() } } impl Ser for i32 { fn ser(&self) -> usize { 0 } }
impl Ser for E { fn ser(&self) -> usize { Ser::ser(&private::Into::<String>::into(private::Clone::clone(self))) } }
macro_rules! m { ($t:ty) => { impl Ser for Vec<$t> { fn ser(&self) -> usize { self.iter().map(|e| Ser::ser(&private::Into::<String>::into(private::Clone::clone(e)))).sum() } } } } m!(E);
fn main() { println!("{} {}", E("abc".into()).ser(), vec![E("a".into())].ser()); }
