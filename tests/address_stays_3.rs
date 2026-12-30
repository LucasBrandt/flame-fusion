struct D(u32);
impl Drop for D { fn drop(&mut self) { print!("d{} ", self.0); } }
struct W { a: D, b: D, n: N }
#[derive(Debug)]
struct N { v: Vec<u32> }
fn at<T>(x: &T) -> usize { x as *const T as usize }
fn mk(n: u32) -> W { W { a: D(n), b: D(n + 1), n: N { v: vec![n] } } }
struct L { d: D, next: Option<Box<L>> }
fn main() {
    let mut w = mk(1); let k = at(&w); let kn = at(&w.n);
    let a = w.a; w = mk(10); println!("| {} {}", k == at(&w), a.0);
    let n = w.n; w = mk(20); println!("| {} {} {:?} {:?}", k == at(&w), kn == at(&w.n), n, w.n);
    let t = (w.b, n); w = mk(30); println!("| {} {:?}", t.0.0, t.1);
    let mut l = L { d: D(100), next: Some(Box::new(L { d: D(101), next: None })) }; let k = at(&l);
    while let Some(x) = l.next.take() { l = *x; println!("| {} {}", l.d.0, k == at(&l)); }
    let mut l = L { d: D(200), next: Some(Box::new(L { d: D(201), next: None })) }; let k = at(&l);
    if let Some(x) = l.next { l = *x; println!("| {} {}", l.d.0, k == at(&l)); }
    let mut arr = [mk(40), mk(50)]; let [p, _] = arr; arr = [mk(60), mk(70)]; println!("| {} {}", p.a.0, arr[0].a.0);
    let r = std::panic::catch_unwind(move || { let mut z = mk(80); z = { let b = z.b; if b.0 == 81 { panic!("x") } mk(90) }; z.a.0 }); println!("| {}", r.is_err());
}
