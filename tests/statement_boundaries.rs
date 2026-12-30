macro_rules! unit { () => { { () } }; }
#[derive(Copy, Clone)] struct X;
macro_rules! sb { ($expr:expr) => { let _: fn(X) -> X = { $expr |x| x }; () = match X { X if false => $expr | X if false => {} X => {} }; }; }
macro_rules! nb { ($expr:expr) => { () = { $expr |x| x }; () = match x { X if false => $expr | X, X => {} }; }; }
fn main() {
    let _: fn(X) -> X = { if true {} |x| x };
    let _: fn(X) -> X = { if true {} else {} |x| x };
    let _: fn(X) -> X = { match () { () => {} } |x| x };
    let _: fn(X) -> X = { { () } |x| x };
    let _: fn(X) -> X = { unsafe {} |x| x };
    let _: fn(X) -> X = { while false {} |x| x };
    let _: fn(X) -> X = { loop { break; } |x| x };
    let _: fn(X) -> X = { for _ in 0..0 {} |x| x };
    let _: fn(X) -> X = { const {} |x| x };
    let _: fn(X) -> X = { unit! {} |x| x };
    let x = X; () = { "" |x| x };
    let x = X; () = { ("") |x| x };
    let x = X; () = { [""] |x| x };
    let x = X; () = { unit!() |x| x };
    let x = X; () = { unit![] |x| x };
    let x = X; () = match x { X if false => if true {} | X if false => {} X => {} };
    let x = X; () = match x { X if false => if true {} else {} | X if false => {} X => {} };
    let x = X; () = match x { X if false => match () { () => {} } | X if false => {} X => {} };
    let x = X; () = match x { X if false => { () } | X if false => {} X => {} };
    let x = X; () = match x { X if false => unsafe {} | X if false => {} X => {} };
    let x = X; () = match x { X if false => while false {} | X if false => {} X => {} };
    let x = X; () = match x { X if false => loop { break; } | X if false => {} X => {} };
    let x = X; () = match x { X if false => for _ in 0..0 {} | X if false => {} X => {} };
    let x = X; () = match x { X if false => const {} | X if false => {} X => {} };
    let x = X; () = match x { X if false => "" | X, X => {} };
    let x = X; () = match x { X if false => ("") | X, X => {} };
    let x = X; () = match x { X if false => [""] | X, X => {} };
    let x = X; () = match x { X if false => unit! {} | X, X => {} };
    let x = X; () = match x { X if false => unit!() | X, X => {} };
    let x = X; sb!(if true {});
}
impl std::ops::BitOr<X> for () { type Output = (); fn bitor(self, _: X) {} }
impl std::ops::BitOr<X> for &str { type Output = (); fn bitor(self, _: X) {} }
impl<T, const N: usize> std::ops::BitOr<X> for [T; N] { type Output = (); fn bitor(self, _: X) {} }
