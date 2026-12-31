// Where a type begins and ends for a macro, and where clauses on types.
macro_rules! k { ($t:ty) => { "ty" }; ($($t:tt)*) => { "tokens" } }
macro_rules! ty { ($t:ty) => { [k!(impl $t), k!(dyn $t)] } }
macro_rules! path { ($t:path) => { [k!(impl $t), k!(dyn $t)] } }
macro_rules! ident { ($t:ident) => { [k!(impl $t), k!(dyn $t)] } }
macro_rules! tt { ($t:tt) => { [k!(impl $t), k!(dyn $t)] } }
macro_rules! life { ($t:lifetime) => { [k!(impl $t), k!(dyn $t)] } }
fn main() {
    println!("{:?} {:?} {:?} {:?} {:?} {:?}", ty!(u8), ty!(Clone), path!(Clone), ident!(Clone), tt!(Clone), life!('a));
    let v: Of<u8> = vec![3]; let l: Late<u8> = Some(v[0]); println!("{:?} {}", l, v[0].name());
    println!("{} {} {} {}", k!(dyn &), k!(impl), k!(dyn), k!(impl [u8]));
}
trait Mark { fn name(&self) -> u8 { 1 } }
impl Mark for u8 {}
type Of<T> where T: Mark = Vec<T>;
type Late<T> where T: Mark, = Option<T>;
trait Has { type Out<'a> where Self: 'a; }
impl Has for u8 { type Out<'a> = &'a u8 where Self: 'a; }
fn later<F: std::future::Future>(_: std::pin::Pin<Box<dyn std::future::Future<Output = F::Output>>>) {}
#[allow(dead_code)]
fn any(f: impl std::future::Future) { let _ = f; let _ = later::<std::future::Ready<u8>>; }
#[test]
fn unused() {}

// A doc comment in what a macro takes is not there, and a macro may be called macro_rules.
macro_rules! described {
    (
        /// what it is
        $n:ident /** and what it is worth */ = $e:expr
    ) => {
        /// a constant
        const $n: u8 = $e;
    };
    () => { 7 };
}
described!(EIGHT = 8);
macro_rules! macro_rules { () => { struct Made; } }
macro_rules! {}
#[allow(dead_code)]
fn described_too() -> (u8, Made) { (EIGHT + described!(), Made) }
