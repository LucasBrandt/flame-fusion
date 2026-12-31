pub fn whose() -> &'static str { "the crate" }
pub fn other() -> &'static str { "the crate" }
pub const K: u8 = 1;
pub struct Unit;
impl Unit { pub fn new() -> &'static str { "the crate" } }
pub mod deep { pub fn whose() -> &'static str { "the crate" } }
#[macro_export] macro_rules! name { () => { "the crate" } }
