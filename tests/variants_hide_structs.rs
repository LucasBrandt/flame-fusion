mod inner { pub mod deep {
#[derive(Debug, Clone)] pub struct Day { pub p: Option<i32> } #[derive(Debug, Clone)] pub struct End { pub t: bool } pub mod public { #[derive(Debug)] pub enum Component { Day(i32), End(Day2) } #[derive(Debug)] pub struct Day2 { pub t: bool } }
#[derive(Debug)] pub enum Component { Day(Day), End(End), Pair(Day, End) }
impl TryFrom<(u8, Component)> for public::Component { type Error = String; fn try_from((v, c): (u8, Component)) -> Result<Self, String> { Ok(match c { Component::Day(Day { p }) => public::Component::Day(p.unwrap_or(v as i32)), Component::End(End { t }) => public::Component::End(public::Day2 { t }), Component::Pair(Day { p }, _) => return Err(format!("{p:?}")) }) } }
impl Component { pub fn a(&self) -> i32 { match self { Component::Day(Day { p: Some(x) }) => *x, Component::Day(_) => 0, Self::End(End { t: true }) => 1, _ => 2 } } pub fn mk() -> Self { Component::Day(Day { p: Some(3) }) } }
} }
use inner::deep::*; struct Pair; impl Pair { fn n() -> i32 { 4 } } mod other { #[derive(Debug)] pub struct Component; }
fn main() { println!("{} {:?}", Pair::n(), other::Component); for c in [Component::mk(), Component::Day(Day { p: None }), Component::End(End { t: true }), Component::Pair(Day { p: None }, End { t: false })] { println!("{}", c.a()); println!("{:?}", public::Component::try_from((9, c))); } }
