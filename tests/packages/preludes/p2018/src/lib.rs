#![allow(warnings)]
// What the prelude has, and where a `use` begins, go by the edition of the crate. (Run in each of them.)
use std::iter::FromIterator;
use std::fmt::Debug;
struct S;
impl S { fn try_into(&self) -> &'static str { "own" } }
impl std::convert::TryFrom<S> for u8 { type Error = (); fn try_from(_: S) -> Result<u8, ()> { Ok(1) } }
trait Shown { fn shown(self) -> String; }
impl Shown for &'static str { fn shown(self) -> String { self.to_string() } }
impl Shown for Result<u8, ()> { fn shown(self) -> String { "std's".to_string() } }
mod with { use super::*; use std::convert::TryInto; pub fn go() { println!("{}", S.try_into().shown()); } }
mod under { use super::*; use std::convert::TryInto as _; pub fn go() { println!("{}", S.try_into().shown()); } }
mod all { use super::*; use std::convert::*; pub fn go() { println!("{}", S.try_into().shown()); } }
mod early { use super::*; use std::prelude::rust_2021::*; pub fn go() { println!("{}", S.try_into().shown()); } }
trait Mine { fn try_into(self) -> String; fn into_future(self) -> &'static str; }
impl Mine for u8 { fn try_into(self) -> String { format!("mine {}", self) } fn into_future(self) -> &'static str { "my future" } }
impl<T: Debug> Mine for Vec<T> { fn try_into(self) -> String { format!("mine {:?}", self) } fn into_future(self) -> &'static str { "my future" } }
trait Kind { fn kind(self) -> &'static str; }
impl Kind for u8 { fn kind(self) -> &'static str { "value" } }
impl<'a> Kind for &'a u8 { fn kind(self) -> &'static str { "reference" } }
fn kind<T: Kind>(x: T) -> &'static str { x.kind() }
fn boxed() -> Box<[u8]> { vec![1, 2].into_boxed_slice() }
pub mod globs;
pub fn run() {
    println!("{}", S.try_into().shown());
    with::go(); under::go(); all::go(); early::go();
    println!("{} {}", 3u8.try_into(), vec![1].try_into());
    println!("{} {}", 3u8.into_future(), vec![1].into_future());
    println!("{}", IntoIterator::into_iter(boxed()).map(kind).next().unwrap());
    let v: Vec<u8> = FromIterator::from_iter(boxed()); println!("{:?}", v); println!("{}", IntoIterator::into_iter(boxed()).map(kind).next().unwrap());
    println!("{}", std::iter::IntoIterator::into_iter(boxed()).map(kind).next().unwrap());
    println!("{}", boxed().into_iter().map(kind).next().unwrap());
    let all: Vec<&str> = vec![boxed()].into_iter().flat_map(IntoIterator::into_iter).map(kind).collect(); println!("{:?}", all);
}
