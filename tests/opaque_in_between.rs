// What is known about a function stays, while another is read to see what its `impl Trait` is.
mod state {
    use std::panic::AssertUnwindSafe;
    trait Foo { fn name(&self) -> String; fn many(&self) -> Vec<u32> { vec![1, 2] } }
    struct A(u8);
    impl Foo for A { fn name(&self) -> String { format!("A{}", self.0) } }
    struct D(&'static str);
    impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
    fn o1(n: u8) -> impl Foo { A(n) }
    fn o2(n: u8) -> impl Foo { let mut x = n; x += 1; A(x) }
    fn o3(n: u8) -> impl Foo { A(n + 2) }
    fn o4(n: u8) -> impl Foo { A(n + 3) }
    fn o5<const N: usize>(n: u8) -> impl Foo { A(n + N as u8) }
    fn letter<const C: char, const B: bool>() -> char { println!("{}", o1(1).name()); println!("{} {:?} {}", C, C, B); let c = C; let s = [C, 'x']; println!("{:?} {}", s, B); println!("{}", o5::<3>(1).name()); println!("{} {:?}", C, Some(B)); c }
    fn through() -> i32 { let a = AssertUnwindSafe(5); let b = a.0 + 1; println!("{}", o2(1).name()); b + a.0 }
    fn slices() { let a = [D("a"), D("b"), D("c")]; let [x, ..] = a; println!("{}", o3(1).name()); println!("end {}", x.0); }
    fn loops() { let mut v = Vec::new(); for x in &v { let y: &u8 = x; println!("{}", y); } println!("{}", o4(2).name()); v.push(3); for x in &v { println!("{}", x); } }
    fn unsized_t<T: ?Sized + AsRef<[u8]>>(t: &T) -> usize { let n = t.as_ref().len(); println!("{}", o1(n as u8).name()); t.as_ref().len() + n }
    fn refs(o: &mut Option<u32>, p: &(u32, Option<String>)) { match o { Some(x) => { *x += 1; println!("{}", o2(3).name()); *x += 1; } None => {} } let (a, b) = p; println!("{}", o1(*a as u8).name()); if let Some(b) = b { println!("{}", b); } }
    fn moves() { let s = String::from("s"); let t = s; println!("{}", o3(5).name()); let c = move || t.len(); println!("{}", c()); let x = D("moved"); let k = move || { let y = x; println!("{}", o4(6).name()); y.0.len() }; println!("{}", k()); }
    pub fn main() { letter::<'q', true>(); println!("{}", through()); slices(); loops(); println!("{}", unsized_t("abc")); let mut o = Some(3); refs(&mut o, &(1, Some("z".into()))); println!("{:?}", o); moves(); }
}

mod loops {
    trait Foo { fn all(&self) -> Vec<u32>; }
    impl Foo for u8 { fn all(&self) -> Vec<u32> { vec![*self as u32] } }
    fn lots(n: u8) -> impl Foo { let mut v = Vec::new(); for x in &v { let y: &u8 = x; println!("{}", y); } v.push(n); v[0] }
    pub fn main() { let mut w = Vec::new(); for x in &w { let y: &String = x; println!("{}", y); } let k = lots(4); for x in k.all() { println!("{}", x); } w.push(String::from("a")); for x in &w { println!("{}", x); } }
}

fn main() {
    state::main();
    loops::main();
}
