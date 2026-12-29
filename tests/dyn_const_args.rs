trait Foo<const N: usize> { fn myfun(&self) -> usize; } trait Bar<const N: usize>: Foo<N> {} struct F<const N: usize>; struct B<const N: usize>;
impl<const N: usize> Foo<N> for F<N> { fn myfun(&self) -> usize { N } } impl<const N: usize> Foo<N> for B<N> { fn myfun(&self) -> usize { N + 2 } } impl<const N: usize> Bar<N> for B<N> {}
fn a<const N: usize>(x: &dyn Foo<N>) -> usize { x.myfun() } fn b(x: &dyn Foo<3>) -> usize { x.myfun() } fn d<T: ?Sized + Foo<3>>(x: &T) -> usize { x.myfun() } fn e(x: &dyn Bar<3>) -> usize { d(x) }
fn main() { println!("{}", a(&F::<4>)); println!("{}", b(&F::<3>)); println!("{}", d(&B::<3>)); println!("{}", e(&B::<3>)); println!("{}", a(&B::<3>)); }
