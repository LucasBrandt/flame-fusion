// exit: d2
use std::collections::*;
#[derive(Debug, Clone, Default)] struct D(i32); impl Drop for D { fn drop(&mut self) { print!(" d{}", self.0) } }
fn i(n: usize) -> usize { print!(" i{n}"); n } fn x(n: i32) -> i32 { print!(" x{n}"); n } fn d(n: i32) -> D { print!(" n{n}"); D(n) }
struct S { a: i32, d: D, v: Vec<i32>, t: (i32, D) } fn g(s: &mut S) -> &mut S { print!(" g"); s } fn r(v: &mut Vec<i32>) -> &mut Vec<i32> { print!(" r"); v }
macro_rules! t { ($($b:tt)*) => { print!("{}:", stringify!($($b)*).chars().take(24).filter(|c| *c != '\n').collect::<String>()); { $($b)* } println!(); } }
fn main() {
 let mut v = vec![1, 2, 3]; let mut w = vec![D(1), D(2), D(3)]; let mut a = [1, 2, 3]; let mut vv = vec![vec![1, 2], vec![3, 4]]; let mut q = VecDeque::from([D(7), D(8)]); let mut s = S { a: 1, d: D(5), v: vec![1, 2], t: (1, D(6)) }; let mut m: HashMap<i32, i32> = HashMap::from([(1, 1)]); let mut bm = BTreeMap::from([(1, D(1))]);
 t!(v[i(1)] = x(5);); t!(v[i(1)] += x(5);); t!(a[i(0)] = x(9);); t!(a[i(0)] *= x(2);); t!(w[i(1)] = d(9);); t!(q[i(1)] = d(4);); t!(vv[i(1)][i(0)] = x(8);); t!(vv[i(1)][i(0)] -= x(1);); t!(r(&mut v)[i(2)] = x(3);); t!(r(&mut v)[i(2)] += x(3););
 t!(g(&mut s).a = x(4);); t!(g(&mut s).a += x(4);); t!(g(&mut s).d = d(11);); t!(g(&mut s).v[i(0)] = x(2);); t!(g(&mut s).v[i(0)] += x(2);); t!(g(&mut s).t.1 = d(12);); t!(*m.get_mut(&x(1)).unwrap() = x(2);); t!(*m.entry(x(1)).or_insert(x(3)) += x(4);); t!(*bm.get_mut(&x(1)).unwrap() = d(20););
 let mut st = vec![String::from("a")]; t!(st[i(0)] = x(3).to_string();); t!(st[i(0)] += &x(3).to_string();); let mut o = vec![Some(1)]; t!(o[i(0)] = Some(x(2));); let mut b = Box::new(D(1)); t!(*b = d(3);); t!(b.0 = x(2););
 let mut k = 0; w[{ k += 1; k }] = D(40); println!(" {k} {w:?}"); v[{ k += 1; k }] += 1; println!("{k} {v:?}"); let mut n = 0; v[n] = { n += 1; 50 }; println!("{v:?} {n}"); 
 let mut e = [[0; 2]; 2]; t!(e[i(1)][i(1)] = x(7);); println!("{e:?} {a:?} {vv:?} {st:?} {o:?} {} {:?} {m:?}", s.a, s.v); let mut f = 1.5; f += { f = 2.0; f }; println!("{f}"); let mut z = 1; z += { z = 10; z }; println!("{z}"); let mut z2 = vec![1]; z2[0] += { z2.push(3); z2.len() as i32 }; println!("{z2:?}"); let mut str = String::from("x"); str += { "y" }; println!("{str}");
 let c = std::cell::Cell::new(1); let y = c.get() + { c.set(5); c.get() } * c.get(); println!("{y}"); let mut p = 1; let q2 = p + { p += 1; p } + p; println!("{q2}"); let arr = [{ p += 1; p }, p, { p *= 2; p }]; println!("{arr:?}"); let u = (p, { p = 0; p }, p); println!("{u:?}"); let h = Some(p).map(|q| { p = q + 1; p }).unwrap_or(p) + p; println!("{h}"); let j = p.max({ p = 100; 3 }); println!("{j} {p}");
}
