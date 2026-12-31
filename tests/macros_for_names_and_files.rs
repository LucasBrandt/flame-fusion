// Macros where a name, a file, a function of C or a whole statement is wanted.
macro_rules! name { () => { "PATH" } }
macro_rules! file { () => { "data/three_and_one.in" } }
macro_rules! functions { ($($n:ident),*) => { $(fn $n(x: i32) -> i32;)* } }
macro_rules! let_it { ($s:stmt) => { { $s } } }
macro_rules! both { ($s:stmt, $e:expr) => { { $s; $e } } }
extern "C" { functions!(abs, labs); pub static mut environ: *const *const u8; functions! { toupper } }
const _: () = {
    macro_rules! inner { () => { 4 } }
    assert!(inner!() == 4);
};
fn main() {
    println!("{} {} {}", unsafe { abs(-3) }, unsafe { toupper(97) }, unsafe { environ.is_null() });
    println!("{} {}", env!(name!()).is_empty(), option_env!(name!()).is_some());
    println!("{} {}", include!(file!()), include_str!(file!()).len());
    println!("{}", include_bytes!(file!()).len());
    let () = let_it!(let _x = 4);
    println!("{}", both!(let x = 4, x * 2));
}
