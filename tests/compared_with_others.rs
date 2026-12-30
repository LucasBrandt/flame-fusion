// Two types derived or of std: does one compare with the other? Where the choice between two methods asks.
use std::collections::*; use std::rc::Rc; use std::borrow::Cow; use std::cmp::Ordering;
#[derive(PartialEq, PartialOrd, Eq, Ord, Debug, Clone, Copy, Hash)] struct A(i32);
#[derive(PartialEq, PartialOrd, Debug, Clone, Copy)] struct G<T>(T);
#[derive(PartialEq, PartialOrd, Debug, Clone)] enum E<T> { X(T), Y }
#[derive(Debug)] struct H<T>(T);
impl<T: PartialEq<U>, U> PartialEq<H<U>> for H<T> { fn eq(&self, o: &H<U>) -> bool { self.0 == o.0 } }
impl PartialEq<A> for i32 { fn eq(&self, _: &A) -> bool { true } }
impl PartialOrd<A> for i32 { fn partial_cmp(&self, _: &A) -> Option<Ordering> { None } }
struct Has<T, U: ?Sized>(T, std::marker::PhantomData<U>);
impl<T: PartialEq<U>, U: ?Sized> Has<T, U> { fn eq_(&self) -> &'static str { "eq" } }
impl<T: PartialOrd<U>, U: ?Sized> Has<T, U> { fn ord_(&self) -> &'static str { "ord" } }
trait Not2 { fn eq_(&self) -> &'static str { "-" } fn ord_(&self) -> &'static str { "-" } }
impl<T, U: ?Sized> Not2 for Has<T, U> {}
macro_rules! h { ($($a:expr => $t:ty),* $(,)?) => { $( { let h = Has::<_, $t>($a, std::marker::PhantomData); println!("{} == {}: {} {}", stringify!($a), stringify!($t), h.eq_(), h.ord_()); } )* } }
fn main() {
    h! { A(1) => A, A(1) => i32, 1 => A, 1 => i32, 1 => i64, 1.0 => f64, 1.0 => i32, 1u8 => A,
        G(1) => G<i32>, G(1) => G<A>, G(1) => i32, G(A(1)) => G<A>, G(A(1)) => A, G(1.0) => G<i32>, G(1u8) => G<i32>,
        E::X(1) => E<i32>, E::X(1) => E<A>, E::X(1) => A, E::Y::<A> => E<A>, E::X(G(1)) => E<G<i64>>,
        H(1) => H<i32>, H(1) => H<A>, H(A(1)) => H<i32>, H(1) => i32,
        Some(1) => Option<i32>, Some(1) => Option<A>, Some(A(1)) => A, Some(A(1)) => Option<A>, None::<A> => Option<i32>,
        vec![1] => Vec<i32>, vec![1] => Vec<A>, vec![1] => [A; 2], vec![1] => [i32], vec![1] => &[A], vec![A(1)] => Vec<i32>, vec![A(1)] => A, vec![1] => VecDeque<i32>, 
        [1] => [A; 1], [1] => [A], [1] => Vec<A>, [1] => [A; 2], [A(1)] => [i32; 1],
        (1, A(1)) => (i32, A), (1, A(1)) => (A, A), (1,) => (A,), () => (),
        Box::new(1) => Box<i32>, Box::new(1) => Box<A>, Box::new(A(1)) => A, Rc::new(1) => Rc<A>, Rc::new(A(1)) => Rc<A>,
        &1 => &i32, &1 => &A, &1 => i32, &A(1) => &i32, &A(1) => &A, &mut 1 => &i32, &1 => &mut i32, &G(1) => &G<A>,
        "a" => &str, "a" => str, "a" => String, String::new() => str, String::new() => &str, String::new() => Cow<str>, Cow::Borrowed("a") => &str, "a" => Cow<str>, 
        'a' => char, 'a' => A, 1 => char, true => bool, 
        HashSet::from([1]) => HashSet<i32>, HashSet::from([1]) => HashSet<A>, BTreeMap::from([(1, A(1))]) => BTreeMap<i32, A>, BTreeMap::from([(1, A(1))]) => BTreeMap<i32, i32>,
        VecDeque::from([1]) => Vec<A>, VecDeque::from([1]) => VecDeque<A>, VecDeque::from([1]) => VecDeque<i32>, LinkedList::from([1]) => LinkedList<A>,
        Ok::<i32, A>(1) => Result<i32, A>, Ok::<i32, A>(1) => Result<A, A>, Ordering::Less => Ordering, Ordering::Less => i32,
        std::cell::Cell::new(1) => std::cell::Cell<i32>, std::cell::Cell::new(1) => i32, 0..1 => std::ops::Range<i32>, 0..1 => std::ops::Range<i64>, std::cmp::Reverse(1) => std::cmp::Reverse<i32>, std::cmp::Reverse(1) => std::cmp::Reverse<A>,
        std::time::Duration::ZERO => std::time::Duration, std::path::PathBuf::new() => str, std::path::PathBuf::new() => std::path::Path, std::path::PathBuf::new() => String,
    }
}
