// `x.fmt(f)` with several of the traits in scope: the one that the type has.
use std::fmt::{self, Debug, Display, Formatter};
use std::ops::Range;
struct S<T> { v: T, span: Range<usize>, list: Vec<T>, own: Own, own2: Both }
struct Own; impl Display for Own { fn fmt(&self, f: &mut Formatter) -> fmt::Result { f.write_str("own") } }
struct Both; impl Debug for Both { fn fmt(&self, f: &mut Formatter) -> fmt::Result { f.write_str("Both") } }
impl<T: Debug> Debug for S<T> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        self.v.fmt(f)?; f.write_str(" <")?; self.span.fmt(f)?; f.write_str(">")?;
        self.list.fmt(f)?; self.own.fmt(f)?; self.own2.fmt(f)?; Some(1).fmt(f)?; ().fmt(f)
    }
}
fn main() { println!("{:?} {:#?}", S { v: 1u8, span: 0..3, list: vec![1], own: Own, own2: Both }, S { v: "x", span: 0..3, list: vec!["y"], own: Own, own2: Both }); }
