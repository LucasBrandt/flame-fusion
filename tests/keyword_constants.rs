// Constants, variants and variables called END, BEGIN and __FILE__.
mod e1 {
const END: usize = 5; const BEGIN: usize = 1; struct R; impl R { const END: u8 = 2; const BEGIN: u8 = 3; } trait T { const END: u8 = 4; } impl T for u8 {} mod m { pub const END: i32 = 7; pub static BEGIN: &str = "b"; } static mut __END__: i32 = 3; const DATA: i32 = 8; const NIL: i32 = 1; const TRUE: i32 = 2; const ENV: i32 = 3; const __FILE__: i32 = 4; const RUBY_VERSION: i32 = 3; const SELF: i32 = 5;
struct G<X>(X); impl<X> G<X> { const END: usize = std::mem::size_of::<X>(); } #[derive(Debug, Clone, Copy)] enum K { BEGIN, END, NIL, New, Class, Object } #[derive(Debug)] struct END_(i32);
pub fn main() { println!("{} {} {} {} {} {} {}", END, BEGIN, R::END, R::BEGIN, <u8 as T>::END, m::END, m::BEGIN); match 5 { END => println!("e"), _ => {} } match 3 { BEGIN..=END => println!("r"), _ => {} } println!("{} {} {} {} {} {} {}", DATA, NIL, TRUE, ENV, __FILE__, RUBY_VERSION, SELF); println!("{} {:?} {:?} {:?} {:?} {:?}", G::<u16>::END, K::BEGIN, K::END, [K::NIL, K::New], [K::Class, K::Object], END_(1)); match K::END { K::BEGIN => println!("b"), K::END => println!("end"), _ => {} } unsafe { __END__ += 1; println!("{}", __END__); } }
}

fn main() {
    e1::main();
}
