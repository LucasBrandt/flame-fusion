// Functions that go by way of the linker, to the program's own.
mod away {
    #[no_mangle] pub extern "C" fn twice(x: i32) -> i32 { x * 2 }
    #[unsafe(export_name = "other-name")] pub fn text(s: &str, n: usize) -> String { s.repeat(n) }
    pub struct T(pub u8);
    impl T { #[no_mangle] fn made(x: u8) -> T { T(x + 1) } }
    impl Drop for T { fn drop(&mut self) { println!("drop {}", self.0); } }
}
extern "C" { fn twice(x: i32) -> i32; fn abs(x: i32) -> i32; }
unsafe extern "Rust" { #[link_name = "other-name"] safe fn again(_: &str, _: usize) -> String; fn made(x: u8) -> away::T; }
fn main() {
    println!("{} {}", unsafe { twice(-21) }, unsafe { abs(-3) });
    println!("{}", again("ab", 3));
    let f: extern "C" fn(i32) -> i32 = away::twice;
    println!("{}", f(4));
    println!("{}", unsafe { made(7) }.0);
}
