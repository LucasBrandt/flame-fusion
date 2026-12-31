use pm::*;
macro_rules! via { ($a:tt $b:tt) => { spacing!(($a) ($b) (a $a) ($b b)) } }
// What a `$t:tt` had behind it is what its spacing tells, wherever it goes.
macro_rules! put { ($($t:tt)*) => { println!("{}", spacing!($(($t))* ($($t)*) ($($t x)*) ($($t =)*) ($(x $t)*))) } }
macro_rules! one { ($a:tt $b:tt $c:tt) => { println!("{}", spacing!(($a) ($b $a) ($a $b) ($c $a =) ($a x $b) ($a)($b)($c))); two!($a; $b x $c); two!($a $b $c); } }
macro_rules! two { ($a:tt $b:tt $($c:tt)*) => { println!("{}", spacing!(($a) ($b $a) ($a $b) ($a = $b = $($c = $c)*))) } }
fn main() {
    put!(+-x); put!(+ - x); put!(+=x=); put!(x+(y)); put!(< = >); put!(<=>); put!('a+'b); put!(+'b); put!(+"s"+1); put!(a.b.0..1); put!([+]+[-=]);
    one!(+-x); one!(+ - x); one!(+x+); one!(&a=); one!(..=a-); one!(&&a;); one!(# $ ?); one!(#$?);
    println!("{}", spacing!((a <)(= b)));
    println!("{}", spacing!((a < )(= b)));
    println!("{}", spacing!((a <)( = b)(-)(>)));
    println!("{}", spacing!((<)(<)(=)));
    println!("{}", spacing!((<<)(=)(..)(.)));
    println!("{}", spacing!((<)(<=)(&)(&=)));
    println!("{}", spacing!((&<)(=)(=)(=)(>)));
    println!("{}", spacing!((+)(+)(:)(:)(:)));
    println!("{}", spacing!((a;)(;)(!)(= x)(.)(.)(=)));
    println!("{}", spacing!((=)(==)(..)(=)(|)(|)));
    println!("{}", spacing!((x)(=)(y)(=)()(=)));
    println!("{}", via!(< =));
    println!("{}", via!(<< =));
    println!("{}", parsed!());
}
