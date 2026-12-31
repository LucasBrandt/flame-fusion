use std::ops::Deref;
struct S(Vec<u8>, u8);
impl Iterator for S {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        if self.1 == 0 {
            None
        } else {
            self.1 -= 1;
            Some(self.1)
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.1 as usize, Some(self.1 as usize))
    }
}
impl ExactSizeIterator for S {}
impl Deref for S {
    type Target = Vec<u8>;
    fn deref(&self) -> &Vec<u8> {
        &self.0
    }
}
fn f<T: Iterator + Deref<Target = Vec<u8>>>(t: T) -> usize {
    t.len()
}
fn main() {
    println!("{}", f(S(vec![1, 2], 5)));
}
