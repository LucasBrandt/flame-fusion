// refused: comparing iterators over
#[derive(PartialEq)]
struct A(i32);
impl PartialEq<i32> for A {
    fn eq(&self, other: &i32) -> bool {
        self.0 == *other + 1
    }
}

fn main() {
    println!("{}", [A(1), A(2)].into_iter().eq([0, 1]));
}
