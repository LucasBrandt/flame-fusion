use std::collections::*;
fn at<T>(x: &T) -> usize { x as *const T as usize }
#[derive(Clone, Copy, Debug, PartialEq, Default)]
struct P { a: i32, b: [i32; 2] }
const ZERO: P = P { a: 0, b: [0, 0] };
static ONE: P = P { a: 1, b: [1, 1] };
const ARR: [u8; 3] = [1, 2, 3];
const TEXT: String = String::new();
#[derive(Debug, Clone)]
enum E { A(Vec<u8>), B { x: P }, C }
#[derive(Debug)]
struct Node { v: u32, next: Option<Box<Node>> }
struct Unit;
fn part(p: P) -> P { let mut q = p; let k = at(&q); q = P { a: p.a + 1, ..p }; assert_eq!(k, at(&q)); q.b[0] += 1; q }
fn main() {
    let mut x = ZERO; let y = x; let k = at(&x); x = ONE; x.a += 1; println!("{:?} {:?} {:?} {:?} {}", x, y, ZERO, ONE, k == at(&x));
    x = y; x.b[1] = 9; println!("{:?} {:?} {}", x, y, k == at(&x));
    let mut z = x; z = ZERO; z = x; z.a = 77; println!("{:?} {:?}", x, z);
    println!("{:?}", part(x));
    let mut a = ARR; let b = a; let k = at(&a); a = [7; 3]; a[0] = 1; println!("{:?} {:?} {:?} {}", a, b, ARR, k == at(&a));
    let mut s = TEXT; let k = at(&s); s = "abc".to_string(); s.push('d'); println!("{s} {:?} {}", TEXT, k == at(&s));
    let mut e = E::A(vec![1]); let k = at(&e); e = E::B { x }; println!("{:?} {}", e, k == at(&e)); e = E::C; println!("{:?} {}", e, k == at(&e)); let f = e.clone(); e = E::A(vec![]); println!("{:?} {:?}", e, f);
    let mut list = Node { v: 1, next: Some(Box::new(Node { v: 2, next: Some(Box::new(Node { v: 3, next: None })) })) }; let k = at(&list);
    while let Some(n) = list.next { list = *n; print!("{} {} ", list.v, k == at(&list)); } println!("{}", list.v == 3);
    let mut u = Unit; let k = at(&u); u = Unit; println!("{}", k == at(&u));
    let mut it = vec![1, 2, 3].into_iter(); let k = at(&it); it.next(); it = vec![4, 5].into_iter(); println!("{:?} {}", it.collect::<Vec<_>>(), k > 0);
    let mut r = 0..3; let k = at(&r); r.next(); r = 5..9; println!("{:?} {}", r, k == at(&r));
    let (mut c, mut d) = (P::default(), vec![1]); let k = (at(&c), at(&d)); (c, d) = (P { a: 3, b: [3, 3] }, vec![2, 2]); println!("{:?} {:?} {}", c, d, k == (at(&c), at(&d)));
    let mut best = vec![0u8; 2]; let k = at(&best); for i in 1..4 { let cand = vec![i; i as usize]; if cand.len() > best.len() { best = cand; } } println!("{:?} {}", best, k == at(&best));
    let mut cur = vec![1]; let mut all = vec![]; for i in 0..3 { if i == 1 { all.push(cur); cur = vec![]; } cur = { let mut c = cur.clone(); c.push(i); c }; } println!("{:?} {:?}", all, cur);
    let mut f: Box<dyn Fn(i32) -> i32> = Box::new(|x| x + 1); let k = at(&f); let r = f(1); f = Box::new(move |x| x * r); println!("{} {}", f(4), k == at(&f));
    let mut w = std::rc::Rc::new(5); let k = at(&w); let w2 = w.clone(); w = std::rc::Rc::new(6); println!("{} {} {}", w, w2, k == at(&w));
    let mut c = |a: i32| a + 1; let k = at(&c); println!("{} {}", c(1), k == at(&c));
    let mut t = (1, "a".to_string()); let mut g = || { t = (2, "b".to_string()); t.0 }; println!("{}", g()); println!("{:?}", t);
    let mut dq = VecDeque::from([1]); let k = at(&dq); dq = dq.into_iter().map(|x| x + 1).collect(); println!("{:?} {}", dq, k > 0);
}
