// In 2015 a path that starts with `::` begins at the root, where this is.
pub fn whose() -> &'static str { "the module" }
pub fn other() -> &'static str { "the module" }
pub const K: u8 = 2;
pub struct Unit;
impl Unit { pub fn new() -> &'static str { "the module" } }
pub mod deep { pub fn whose() -> &'static str { "the module" } }
