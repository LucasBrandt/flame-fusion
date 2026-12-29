// What stringify! makes of tokens that a macro wrote.
mod e2 {
macro_rules! m { () => { stringify!(a+b,c;d [x,y]{z}(w).f::<T>&&!q) } } macro_rules! n { ($($b:ident),*) => { stringify!($($b,)* $($b;)* $(-$b)* $([$b])* x$($b)*) } } macro_rules! o { ($a:expr,$b:ident) => { stringify!($a+$b,$b.c($a)) } } macro_rules! p { ($($t:tt)*) => { stringify!($($t)*,$($t)*) } }
pub fn main() { println!("{}", m!()); println!("{}", n!(a, b)); println!("{}", o!(1+2,z)); println!("{}", p!(a+b c,d)); println!("{}", stringify!(a+b,c)); }
}

mod e5 {
macro_rules! t { ($($t:tt)*) => { println!("{}", stringify!($($t)* -$($t)-*)) } } macro_rules! e { ($e:expr) => { println!("{}: {}", stringify!($e), stringify!(x+$e)) } }
macro_rules! foo { ($($b:ident),*; $m:ident; $($e:ident),*) => { stringify!($($b,)* $m $(,$e)*) } }
pub fn main() { t!(a+b,c [d]e); e!(a+b*c.d(e)); e!(-1); e!(vec![1,2]); println!("{}", foo!(a, b; c; d, e)); }
}

fn main() {
    e2::main();
    e5::main();
}
