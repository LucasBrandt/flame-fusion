use pm::*;
macro_rules! via { ($a:tt $b:tt) => { spacing!(($a) ($b) (a $a) ($b b)) } }
fn main() {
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
