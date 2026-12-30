mod maps { pub use std::collections::hash_map::*;
  pub mod t { use super::Entry::{Occupied, Vacant}; use super::HashMap;
    pub fn f() { let mut m: HashMap<i32, i32> = HashMap::new(); match m.entry(1) { Vacant(v) => { v.insert(3); } Occupied(_) => unreachable!() } match m.entry(1) { Vacant(_) => unreachable!(), Occupied(o) => println!("{}", o.get()) } } } }
mod order { pub use std::cmp::*; pub mod t { use super::Ordering::*; pub fn f() { println!("{:?}", matches!(1.cmp(&2), Less)); } } }
mod all { pub use std::*; pub mod t { use super::collections::btree_map::Entry::{self, *}; use super::cmp::Ordering::{self, Less}; pub fn f() { let mut m = super::collections::BTreeMap::new(); if let Vacant(v) = m.entry(1) { v.insert('c'); } if let Entry::Occupied(v) = m.entry(1) { println!("{}", v.get()) } let o: Ordering = Less; println!("{o:?}") } } }
fn main() { maps::t::f(); order::t::f(); all::t::f(); }
