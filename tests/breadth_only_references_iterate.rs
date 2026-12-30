struct It<F> { i: i32, f: F }
impl<F: Fn(i32) -> Option<i32>> Iterator for &mut It<F> { type Item = i32; fn next(&mut self) -> Option<i32> { self.i += 1; (self.f)(self.i) } }
struct Ju { i: i32 } impl Iterator for &mut Ju { type Item = i32; fn next(&mut self) -> Option<i32> { self.i += 1; if self.i < 4 { Some(self.i) } else { None } } }
fn main() { let mut j = Ju { i: 0 }; println!("{:?}", (&mut j).collect::<Vec<_>>()); j.i = 1; for x in &mut j { println!("{x}"); } j.i = 0; println!("{:?} {}", (&mut j).map(|x| x + 1).take(2).collect::<Vec<_>>(), j.i); let mut k = It { i: 0, f: |x| if x < 3 { Some(x) } else { None } }; println!("{:?} {}", (&mut k).sum::<i32>(), k.i); }
