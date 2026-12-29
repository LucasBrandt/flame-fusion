mod t { pub trait M { fn end(self) -> String; fn go(self) -> String where Self: Sized { self.end() + "!" } } pub trait S { fn end(self) -> String; fn go(self) -> String where Self: Sized { self.end() + "?" } } }
mod x { pub struct D; pub enum E { D(D), N }
  impl super::t::M for D { fn end(self) -> String { "M for D".into() } } impl super::t::S for D { fn end(self) -> String { "S for D".into() } }
  impl super::t::M for E { fn end(self) -> String { match self { E::D(d) => d.end(), E::N => "n".into() } } } impl super::t::S for E { fn end(self) -> String { match self { E::D(d) => d.end(), E::N => "n".into() } } } }
fn main() { println!("{} {} {} {}", t::M::end(x::E::D(x::D)), t::S::end(x::E::D(x::D)), t::M::go(x::E::D(x::D)), t::S::go(x::E::D(x::D))); let _ = x::E::N; }
