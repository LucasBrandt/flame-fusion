// exit: 101
use std::rc::Rc;
struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum K { A(i32), B(String), C { x: u8 } }
fn by_len(a: &String, b: &String) -> std::cmp::Ordering { a.len().cmp(&b.len()) }
fn main() {
    let d = D("captured");
    let mut v = vec![3, 1, 2];
    v.sort_by(move |a, b| { let _ = &d; print!("."); a.cmp(b) });
    println!("{v:?}");
    let mut v = vec![K::C { x: 1 }, K::B("b".into()), K::A(3), K::B("a".into()), K::A(1)];
    v.sort_unstable();
    println!("{v:?}");
    let (a, m, b) = v.select_nth_unstable(2);
    a[0] = K::C { x: 9 };
    *m = K::A(100);
    b[0] = K::A(-1);
    println!("{v:?}");
    let mut v: Vec<String> = ["ccc", "a", "bb", "b"].iter().map(|s| s.to_string()).collect();
    v.sort_unstable_by(by_len);
    println!("{v:?}");
    let mut v = [5.5, 2.5, -1.0, 9.0];
    v.sort_by(f64::total_cmp);
    v.sort_by(|a, b| b.partial_cmp(a).unwrap());
    println!("{v:?}");
    let mut v = vec![Rc::new(3), Rc::new(1), Rc::new(2)];
    v.sort_unstable_by_key(|r| **r);
    println!("{v:?}");
    let mut v: Vec<Box<dyn Fn() -> i32>> = vec![Box::new(|| 3), Box::new(|| 1)];
    v.sort_by_key(|f| f());
    println!("{}", v[0]());
    let mut u = vec![(); 5];
    let mut n = 0;
    u.sort_by(|_, _| { n += 1; std::cmp::Ordering::Equal });
    println!("{n} {}", u.len());
    let mut v = [1, 2, 3];
    v.select_nth_unstable(3);
}
