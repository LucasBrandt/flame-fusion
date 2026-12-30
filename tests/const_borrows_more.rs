struct P { a: usize, o: Option<usize>, v: [u8; 4] } enum Op { Add(u8), Mul { by: u8 }, Nop }
const fn step(p: &mut P, op: &Op) { match op { Op::Add(n) => p.a += *n as usize, Op::Mul { by } => p.a *= *by as usize, Op::Nop => {} } }
const fn prog(ops: &[Op]) -> usize { let mut p = P { a: 1, o: None, v: [0; 4] }; let mut i = 0; while i < ops.len() { step(&mut p, &ops[i]); if let Some(o) = &mut p.o { *o += 1; } else { p.o = Some(1); } p.v[i % 4] += 1; i += 1; } match p.o { Some(o) => p.a * 100 + o * 10 + p.v[0] as usize, None => 0 } }
const fn count(s: &str, c: u8) -> usize { let b = s.as_bytes(); let mut n = 0; let mut i = 0; while i < b.len() { if b[i] == c { n += 1; } i += 1; } n }
const fn split_at(b: &[u8], at: usize) -> usize { let (x, y) = b.split_at(at); x.len() * 10 + y.len() } const fn opt(x: Option<&mut usize>) -> usize { match x { Some(x) => { *x += 1; *x } None => 0 } }
const fn nested(x: &mut (usize, [usize; 2])) -> usize { let (a, b) = x; *a += 1; b[1] = *a; let [p, q] = b; *p += *q; x.1[0] * 10 + x.1[1] } struct W<'a> { r: &'a mut usize } impl W<'_> { const fn inc(&mut self) { *self.r += 1; } }
const fn hash(s: &str) -> u32 { let mut h = 0x811c9dc5u32; let b = s.as_bytes(); let mut i = 0; while i < b.len() { h ^= b[i] as u32; h = h.wrapping_mul(0x01000193); i += 1; } h } struct E<const N: usize>; impl<const N: usize> E<N> { fn n(&self) -> usize { N } }
fn main() {
    println!("{}", E::<{ prog(&[Op::Add(3), Op::Mul { by: 5 }, Op::Nop, Op::Nop, Op::Add(1)]) }>.n());
    println!("{}", E::<{ count("hello", b'l') }>.n());
    println!("{}", E::<{ let mut x = 4; opt(Some(&mut x)) + x }>.n());
    println!("{}", E::<{ nested(&mut (1, [5, 6])) }>.n());
    println!("{}", E::<{ let mut n = 3; let mut w = W { r: &mut n }; w.inc(); w.inc(); n }>.n());
    println!("{}", E::<{ hash("abc") as usize % 1000 }>.n());
    println!("{}", E::<{ let mut a = [[0usize; 2]; 2]; let r = &mut a[1]; r[0] = 3; let s = &mut r[1]; *s = 4; a[1][0] * 10 + a[1][1] }>.n());
    println!("{}", E::<{ let mut a = 1; { let b = &mut a; let c = &mut *b; *c += 2; *b += 3; } let d = a; a = 0; d + a }>.n());
    println!("{}", E::<{ let mut i = 0; let r = 'a: loop { let mut j = 0; while j < 5 { if i * j == 6 { break 'a i * 10 + j; } j += 1; } i += 1; }; r }>.n());
    println!("{}", E::<{ let x = &mut 5; *x += 1; *x }>.n());
}
