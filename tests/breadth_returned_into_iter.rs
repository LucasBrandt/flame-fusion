struct P<T, S> { a: Vec<T>, s: S }
impl<T, S> IntoIterator for P<T, S> { type Item = T; type IntoIter = std::vec::IntoIter<T>; fn into_iter(self) -> Self::IntoIter { self.a.into_iter() } }
struct Comma;
fn made(b: bool) -> Result<P<i32, Comma>, ()> { let mut p = P { a: vec![], s: Comma }; p.a.push(1); if b { Ok(p) } else { Err(()) } }
fn f(b: bool) -> Result<impl IntoIterator<Item = i32>, ()> { made(b) }
fn h() -> impl IntoIterator<Item = i32> { made(true).unwrap() }
fn v(n: i32) -> impl IntoIterator<Item = i32> { vec![n, 2] }
fn w(n: i32) -> impl IntoIterator<Item = i32, IntoIter = impl ExactSizeIterator<Item = i32>> { [n, 2] }
fn o<'a>(s: &'a [String]) -> impl IntoIterator<Item = &'a str> + 'a { s.iter().map(|x| x.as_str()) }
fn g(b: bool) -> Result<i32, ()> { let mut n = 0; for x in f(b)? { match x { 1 => n += x, _ => {} } } Ok(n) }
fn main() {
    println!("{:?} {:?}", g(true), g(false));
    println!("{:?} {:?} {}", h().into_iter().collect::<Vec<_>>(), v(5).into_iter().map(|x| x + 1).sum::<i32>(), w(1).into_iter().len());
    let mut all = Vec::new();
    all.extend(v(7));
    for x in v(1) { all.push(x); }
    println!("{:?} {:?}", all, o(&["a".to_string(), "b".to_string()]).into_iter().collect::<String>());
    println!("{:?}", h().into_iter().zip(v(3)).collect::<Vec<_>>());
}
