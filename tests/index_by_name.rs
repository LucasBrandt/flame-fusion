use std::ops::Index;
struct Row<M> { mat: M }
struct Mat<T> { data: Vec<T> }
impl<T> Index<usize> for Mat<T> { type Output = T; fn index(&self, i: usize) -> &T { &self.data[i] } }
impl<'a, T> Index<usize> for &'a Mat<T> { type Output = T; fn index(&self, i: usize) -> &T { (*self).index(i) } }
impl<T, M: Index<usize, Output = T>> Index<usize> for Row<M> { type Output = T; fn index(&self, i: usize) -> &T { &self.mat[i] } }
fn main() { let m = Mat { data: vec![1, 2] }; let r = Row { mat: &m }; println!("{}", r.index(1)); println!("{}", r[0]); }
