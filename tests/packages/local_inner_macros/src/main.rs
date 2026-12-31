// What a macro with local_inner_macros writes is looked for in its own crate, whoever makes the call.
macro_rules! name { () => { "main's" } }
macro_rules! mine { () => { "mine" } }
near::makes!(made);
near::makes_macro!(written);
near::local_item!(FOUR);
mod math {
    use near::assert_near;
    pub fn f() { assert_near!(1.0, 1.0); assert_near!(1.0, 1.05, epsilon = 0.1); }
}
fn main() {
    math::f();
    println!("{} | {:?} {:?} {:?}", near::says!(), near::theirs!(name), near::theirs!(mine), name!());
    println!("{} {}", made(), written!());
    FOUR.with(|f| println!("{}", f));
    println!("{:?} {:?}", near::std_names!(), vec![1]);
}
