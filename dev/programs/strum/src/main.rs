use std::str::FromStr; use strum::{AsRefStr, Display, EnumCount, EnumDiscriminants, EnumIter, EnumString, IntoEnumIterator, IntoStaticStr, VariantNames, EnumProperty};
#[derive(Debug, Clone, PartialEq, EnumIter, EnumString, Display, AsRefStr, IntoStaticStr, EnumCount, VariantNames, EnumProperty)] #[strum(serialize_all = "kebab-case")]
enum Color { DarkRed, #[strum(serialize = "g", to_string = "green")] Green { v: u8 }, #[strum(disabled)] Hidden, #[strum(props(hex = "00f"))] Blue(i32) }
#[derive(Debug, EnumDiscriminants)] #[strum_discriminants(derive(Hash, EnumIter), name(Kind))] enum Shape { Dot, Line(u8), Box { w: u8 } }
fn main() { for c in Color::iter() { println!("{c} {c:?} {} {:?}", c.as_ref(), c.get_str("hex")); }
  println!("{} {:?} {:?}", Color::COUNT, Color::VARIANTS, Color::iter().rev().nth(1)); for s in ["dark-red", "g", "green", "blue", "nope"] { println!("{:?}", Color::from_str(s)); }
  let s: &'static str = Color::DarkRed.into(); println!("{s}"); println!("{:?} {:?}", Kind::from(&Shape::Box { w: 2 }), Kind::iter().collect::<Vec<_>>()); println!("{:?}", [Shape::Dot, Shape::Line(1)]); }
