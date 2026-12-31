trait N {
    fn index(&self, _: usize) -> &'static str {
        "N.index"
    }
}
impl N for &'static str {}
impl N for Vec<u8> {}
impl N for i32 {}
fn a<T: N>(t: Box<T>) {
    println!("{:?}", t.index(0));
    println!("{:?}", (*(&t)).index(0));
    println!("{:?}", (*t).index(0));
    println!("{:?}", (&t).index(0));
}
fn main() {
    a(Box::new("t"));
    a(Box::new(7i32));
    a(Box::new(vec![1u8]));
}
