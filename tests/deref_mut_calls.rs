use std::ops::*;
struct B { v: Vec<i32>, n: (i32, Vec<i32>), s: S } struct S { k: i32, w: Vec<i32> }
struct P(B);
impl Deref for P { type Target = B; fn deref(&self) -> &B { println!("deref"); &self.0 } }
impl DerefMut for P { fn deref_mut(&mut self) -> &mut B { println!("deref_mut"); &mut self.0 } }
impl Index<i32> for P { type Output = S; fn index(&self, i: i32) -> &S { println!("index {i}"); &self.0.s } }
impl IndexMut<i32> for P { fn index_mut(&mut self, i: i32) -> &mut S { println!("index_mut {i}"); &mut self.0.s } }
fn main() { more();
    let mut p = P(B { v: vec![1], n: (1, vec![]), s: S { k: 1, w: vec![3] } });
    p.v.push(2); println!("a"); p.n.0 = 5; println!("b"); p.n.1.push(4); println!("c"); p.s.k += 1; println!("d"); p.v[0] = 7; println!("e");
    p[0].k = 3; println!("f"); p[1].w.push(1); println!("g"); p[2].w[0] += 1; println!("h"); let r = &mut p[3]; r.k = 1; println!("i"); let q = &mut p.v; q.push(1); println!("j");
    let k = p[4].k; println!("k"); let l = p.v.len(); println!("l"); for x in p.v.iter_mut() { *x += 1; } println!("m"); for x in &mut p[5].w { *x += 1; } println!("n"); { let S { k, .. } = &mut p[6]; *k = 1; }
    println!("o"); if let Some(x) = p[7].w.first_mut() { *x = 1; } println!("p"); std::mem::swap(&mut p[8].k, &mut 3); println!("q"); (*p).v[0] = 1; println!("r"); match &mut p.n { (a, _) => *a = 3 } println!("s"); let z = &p[9]; println!("{} {} {}", k, l, z.k);
    match p[10].w { ref mut w => w.push(1) } println!("t"); p[11].w = vec![1]; println!("u"); p[12] = S { k: 1, w: vec![] }; let y = &mut *p; y.v.clear(); println!("v"); p[13].w.sort(); p.deref_mut().v.clear(); p.v.sort_by(|a, b| b.cmp(a));
}
#[test] fn t() {}
fn more() {
    let mut s = String::from("hello"); s[1..3].make_ascii_uppercase(); println!("{s}");
    let mut v = vec![1, 2, 3, 4]; v[1..][..2][0] = 9; v[1..3].sort(); v[..2].swap(0, 1); v[2..][1] += 5; println!("{v:?}");
    let mut g = vec![vec![1, 2, 3], vec![4, 5]]; g[0][1..][1] = 7; g[1..][0].push(3); (&mut g[0][..2])[0] = 6; for x in &mut g[0][1..] { *x *= 2; } println!("{g:?}");
    let mut b: Box<[i32]> = vec![1, 2, 3].into(); b[1..][0] = 5; println!("{b:?}");
}
