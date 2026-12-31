macro_rules! lifted { () => { pub fn lifted() -> &'static str { "lifted" } }; }
#[macro_export]
macro_rules! from_a_function { () => { "from a function" }; }
pub fn hello() -> &'static str { "hello" }
