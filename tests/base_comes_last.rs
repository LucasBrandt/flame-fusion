// What a struct's fields are given comes before the base after ..: if one of them leaves, there never is a base.
struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } } fn d(n: i32) -> D { print!("+{} ", n); D(n) }
struct P { a: D, b: D }
fn f(x: Option<D>) -> Option<i32> { let p = P { b: x?, ..P { a: d(1), b: d(2) } }; print!("made "); Some(p.a.0 + p.b.0) }
fn g(x: Option<D>) -> Option<i32> { let P { a, b: _ } = P { b: x?, ..P { a: d(1), b: d(2) } }; print!("made "); Some(a.0) }
fn h(x: Option<D>) -> Option<i32> { let p = P { b: x?, a: d(1) }; print!("made "); Some(p.a.0) }
fn base() -> P { print!("base "); P { a: d(3), b: d(4) } }
fn i(x: Option<D>) -> i32 { let p = P { b: match x { Some(x) => x, None => return 0 }, ..base() }; p.b.0 }
#[derive(Debug, Clone, Copy)] struct N { a: i32, b: i32, c: i32 }
fn n(s: &str) -> i32 { print!("{} ", s); 1 }
fn nb() -> N { print!("nb "); N { a: 5, b: 6, c: 7 } }
fn j(x: Option<i32>) -> Option<N> { Some(N { b: x?, a: n("a"), ..nb() }) }
fn k() -> N { let mut l = vec![N { a: 0, b: 0, c: 9 }]; N { a: { l[0].c = 8; 1 }, ..l[0] } }
fn main() { more();
    println!("{:?}", f(None)); println!("{:?}", f(Some(D(9)))); println!("{:?}", g(None)); println!("{:?}", g(Some(D(9)))); println!("{:?}", h(None));
    println!("{:?}", i(None)); println!("{:?}", i(Some(D(9)))); println!("{:?} {:?}", j(None), j(Some(2))); println!("{:?}", k());
}
#[allow(dead_code)] fn m(v: &[i32], x: Option<i32>) -> Option<N> { Some(N { b: x?, ..nb() }) .map(|n| N { a: v[n.b as usize], ..nb() }) }
#[allow(dead_code)] fn q(v: &[i32], n: usize) -> P { P { a: D(v[n]), ..base() } }
fn more() { println!("{:?} {:?}", m(&[1, 2], None), m(&[1, 2], Some(1))); println!("{}", std::panic::catch_unwind(|| m(&[1], Some(3)).is_some()).is_err()); println!("{}", std::panic::catch_unwind(|| q(&[1], 3).a.0).is_err()); println!("{}", q(&[1], 0).b.0); }
