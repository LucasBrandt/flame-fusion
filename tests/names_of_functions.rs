mod m { pub fn inner(x: i32) -> i32 { x } } fn plain() {} fn nm<F>(_: F) -> &'static str { std::any::type_name::<F>() }
fn main() { println!("{} {} {}", nm(plain), nm(m::inner), std::any::type_name_of_val(&plain)); fn local() {} println!("{}", nm(local)); println!("{}", nm(5u8)); }
