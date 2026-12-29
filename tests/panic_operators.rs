// exit: 101
use std::ops::{Index, Deref, Add};
struct S(Vec<i32>);
impl Index<usize> for S { type Output = i32; #[track_caller] fn index(&self, i: usize) -> &i32 { &self.0[i] } }
struct U; impl Index<usize> for U { type Output = i32; fn index(&self, i: usize) -> &i32 {
   panic!("U index {i}") } }
trait Tr { #[track_caller] fn go(&self); fn no(&self); #[track_caller] fn dflt(&self) { 
   panic!("dflt") } }
impl Tr for U { fn go(&self) {
   panic!("go") } fn no(&self) {
   panic!("no") } }
struct T(Vec<i32>);
impl Index<usize> for T { type Output = i32; #[track_caller] fn index(&self, i: usize) -> &i32 { if let Some(x) = self.0.get(i) { x } else {
   panic!("index {i}") } } }
impl Add for T { type Output = i32; #[track_caller] fn add(self, o: T) -> i32 {
   panic!("add") } }
impl Deref for S { type Target = str; #[track_caller] fn deref(&self) -> &str {
   panic!("deref") } }
fn main() {
    let t = T(vec![1]);
    let _ = std::panic::catch_unwind(|| { T(vec![1])[7] });
    let _ = std::panic::catch_unwind(|| { let t = T(vec![1]); println!("{}", t[7]); });
    let _ = std::panic::catch_unwind(|| { let t = T(vec![1]); let x = &t[8]; println!("{x}"); });
    let _ = std::panic::catch_unwind(|| { T(vec![]) + T(vec![]) });
   
    let _ = std::panic::catch_unwind(|| { U.go() }); let _ = std::panic::catch_unwind(|| { U.no() }); let _ = std::panic::catch_unwind(|| { U.dflt() });
    let _ = std::panic::catch_unwind(|| { let d: &dyn Tr = &U; d.go() }); let _ = std::panic::catch_unwind(|| { U[3] });
    println!("{}", t[1]);
}
