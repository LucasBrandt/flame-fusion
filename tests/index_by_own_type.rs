use std::ops::{Index, IndexMut, Add, Sub};
#[derive(Clone, Copy, Debug)] struct Span { start: usize, end: usize }
impl Index<Span> for [u8] { type Output = [u8]; fn index(&self, s: Span) -> &[u8] { &self[s.start..s.end] } }
impl IndexMut<Span> for [u8] { fn index_mut(&mut self, s: Span) -> &mut [u8] { &mut self[s.start..s.end] } }
impl Index<Span> for str { type Output = str; fn index(&self, s: Span) -> &str { &self[s.start..s.end] } }
struct Set([bool; 256]);
impl Set { fn find(&self, h: &[u8], span: Span) -> Option<Span> { h[span].iter().position(|&b| self.0[usize::from(b)]).map(|i| { let start = span.start + i; Span { start, end: start + 1 } }) } }
fn main() {
    let mut s = Set([false; 256]); s.0[b'c' as usize] = true;
    println!("{:?}", s.find(b"abcdc", Span { start: 1, end: 5 }));
    let mut v = vec![1u8, 2, 3, 4]; v[..][Span { start: 1, end: 3 }][0] = 9; { let w: &mut [u8] = &mut v; w[Span { start: 0, end: 1 }][0] += 7; }; println!("{:?} {}", v, &"hello"[Span { start: 1, end: 3 }]);
}
