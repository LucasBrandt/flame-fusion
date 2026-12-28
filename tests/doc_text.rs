/// outer
macro_rules! s { ($($t:tt)*) => { stringify!($($t)*) } }
macro_rules! it { ($i:item) => { println!("{}", stringify!($i)); } }
macro_rules! m { ($(#[$a:meta])* $n:ident) => { println!("{:?} {}", [$(stringify!($a)),*], stringify!($n)); } }
fn main() {
 println!("{}", stringify!(/// hello
   struct A; ));
 println!("{}", s!(/// a "quoted" \ line
   x /** block */ y //! inner
   z));
 println!("{}", stringify!(#[doc = "x"] fn f() {}));
 it!(/// docs
   #[derive(Debug)] struct Q { /// field
     a: i32 });
 m!(/// one
    /// two
    #[inline] foo);
 println!("{}", stringify!(a // plain comment
   b /* other */ c));
 println!("{}", stringify!(//// four slashes
   d /*** three */ e /**/ f));
 println!("{}", concat!(stringify!(/// z
 q), "!"));
}
