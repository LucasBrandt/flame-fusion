struct Example<const N: usize>; impl<const N: usize> Example<N> { fn n(&self) -> usize { N } }
trait Marker<const N: usize> { fn m(&self) -> usize { N } }
impl<const N: usize> Marker<N> for Example<N> {}
macro_rules! ext { () => {{ const X: usize = 1337; X }} }
macro_rules! three { () => {{ 3 }} }
macro_rules! gim { ($r: ident) => {{ let $r = 3; *&$r }} }
fn mk() -> impl Marker<{ #[macro_export] macro_rules! cm { () => {{ 3 }} } three!() }> { Example::<{ cm!() }> }
fn main() {
    println!("{}", Example::<{ ext!() }>.n());
    println!("{}", Example::<{ gim!(run) }>.n());
    println!("{}", Example::<{ #[macro_export] macro_rules! g4 { () => {{ 4 }} } g4!() }>.n());
    println!("{}", mk().m());
    let v: [_; gim!(b)] = [0, 0, 0]; println!("{:?}", v);
    let v: [u8; { macro_rules! two { () => {{ 2 }} } two!() }] = [1; three!() - 1]; println!("{:?}", v);
    let v = [0; { macro_rules! two { () => {{ 2 }} } two!() }]; println!("{:?}", v);
    println!("{}", Example::<{ let mut x = 0; let r = &mut x; *r += 5; { let y = &x; *y } }>.n());
    println!("{}", Example::<{ const fn f(x: usize) -> usize { x * 2 } struct Z(usize); let z = Z(f(4)); let Z(q) = z; q + z.0 }>.n());
}
