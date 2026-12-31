// An Ord made from a PartialOrd that has no answer for a NaN: what is derived from both, together or apart, asks cmp or partial_cmp.
use std::cmp::Ordering;
macro_rules! k { ($m:ident, $how:expr) => { mod $m {
    use std::cmp::Ordering;
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct F(pub f64);
    impl Eq for F {}
    impl PartialOrd for F { fn partial_cmp(&self, o: &F) -> Option<Ordering> { self.0.partial_cmp(&o.0) } }
    impl Ord for F { fn cmp(&self, o: &F) -> Ordering { let how: fn(Option<Ordering>) -> Ordering = $how; how(self.partial_cmp(o)) } }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub struct D(pub F, pub i32);
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)]
    #[derive(Ord)]
    pub struct E(pub F, pub i32);
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub struct G<T>(pub T, pub i32);
} } }
k!(unwrap, |x| x.unwrap());
k!(or, |x| x.unwrap_or(Ordering::Equal));
fn t<T: PartialOrd + Ord>(what: &str, a: T, b: T) {
    let q = |f: &dyn Fn() -> String| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f())).unwrap_or("panic".into());
    println!("{} {} {} {} {}", what, q(&|| format!("{:?}", a.partial_cmp(&b))), q(&|| format!("{:?}", a < b)), q(&|| format!("{:?}", a >= b)), q(&|| format!("{:?}", a.cmp(&b))));
}
fn main() {
    std::panic::set_hook(Box::new(|_| ()));
    let n = f64::NAN;
    macro_rules! all { ($m:ident) => { for (x, y) in [(n, 1.0), (1.0, n), (n, n), (1.0, 2.0)] {
        use $m::*;
        let (x, y) = (F(x), F(y));
        println!("- {:?} {:?}", x, y);
        t("own", x, y); t("vec", vec![x], vec![y]); t("option", Some(x), Some(y)); t("tuple", (x, 1), (y, 2)); t("tuple2", (1, x), (1, y)); t("array", [x], [y]);
        t("ref", &x, &y); t("box", Box::new(x), Box::new(y)); t("derived", D(x, 1), D(y, 2)); t("apart", E(x, 1), E(y, 2)); t("generic", G(x, 1), G(y, 2)); t("vec derived", vec![D(x, 1)], vec![D(y, 2)]);
        t("reverse", std::cmp::Reverse(x), std::cmp::Reverse(y));
        t("deque", std::collections::VecDeque::from([x]), std::collections::VecDeque::from([y]));
    } } }
    all!(unwrap); all!(or);
}
