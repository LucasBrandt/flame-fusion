// In 2015 `dyn` is a name, until a macro puts it before a trait.
#![allow(bare_trait_objects)]
struct X; trait Trait { fn hello(&self) -> i32 { 4 } } impl Trait for X {}
macro_rules! tt { ($a:tt) => { & $a Trait } }
macro_rules! id { ($i:ident) => { & $i Trait } }
macro_rules! ty { ($i:ty) => { & $i } }
macro_rules! paren { ($i:ident $($r:tt)*) => { Box<$i $($r)*> } }
fn f_tt(x: &X) -> tt!(dyn) { x }
fn f_id(x: &X) -> id!(dyn) { x }
fn f_ty(x: &X) -> ty!(dyn Trait) { x }
fn f_p() -> paren!(dyn Trait + Send) { Box::new(X) }
pub fn all() { println!("{} {} {} {}", f_tt(&X).hello(), f_id(&X).hello(), f_ty(&X).hello(), f_p().hello()); }
