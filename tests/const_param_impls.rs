// Impls for one value of a constant parameter, and what type_name makes of those.
struct C<const X: char>; struct B<const X: bool>; struct N<const X: i8>; fn n<T>() -> &'static str { std::any::type_name::<T>().rsplit("::").next().unwrap() }
trait Id { fn id() -> i32; } impl Id for C<'a'> { fn id() -> i32 { 1 } } impl Id for C<'b'> { fn id() -> i32 { 2 } } impl Id for B<true> { fn id() -> i32 { 3 } } impl Id for B<false> { fn id() -> i32 { 4 } } impl Id for N<-1> { fn id() -> i32 { 5 } } impl Id for N<1> { fn id() -> i32 { 6 } }
fn main() { println!("{} {} {} {} {} {}", C::<'a'>::id(), C::<'b'>::id(), <B<true>>::id(), B::<false>::id(), N::<-1>::id(), N::<1>::id()); println!("{} {} {}", n::<C<'a'>>(), n::<B<true>>(), n::<N<-1>>()); }
