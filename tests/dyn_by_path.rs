trait C<T> { fn same(&self, t: T) -> bool; } trait D: C<i64> + C<u64> {} impl C<i64> for i64 { fn same(&self, t: i64) -> bool { *self == t } } impl C<u64> for i64 { fn same(&self, t: u64) -> bool { *self == t as i64 } } impl D for i64 {}
trait S { fn n(&self) -> String; } impl S for u8 { fn n(&self) -> String { "u8".into() } } struct Q; impl S for Q { fn n(&self) -> String { "q".into() } }
fn w<X: D>(c: &X) -> bool { <dyn D>::same(c, 22_i64) && <dyn D>::same(c, 23_u64) } fn main() { println!("{}", w(&22)); println!("{} {}", <dyn S>::n(&Q), <dyn S as S>::n(&3u8)); }
