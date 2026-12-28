// exit: 134
// A panic while cleaning up after another cannot be survived.
struct D;
impl Drop for D { fn drop(&mut self) { eprintln!("dropping"); panic!("second"); } }
fn main() { let _d = D; panic!("first"); }
