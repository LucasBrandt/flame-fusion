use pm::*;
/// Outer doc
///  with "quotes"
#[attr]
/// second
#[allow(dead_code)]
/** block
  doc */
#[derive(Dv)]
/// after the derive
pub struct Thing {
    /// field
    a: i32, // plain
    /// last
    pub b: i32,
}
fn main() {
    for p in ATTR.iter().chain(DERIVE) { println!("{p}\n--"); }
    for p in show!(/// one
        fn f() { //! inner
            /*! inner block */ g(1) } /** x */ fn h() {}) { println!("{p}\n=="); }
}
