struct D(&'static str);
impl Drop for D {
    fn drop(&mut self) {
        print!("d:{} ", self.0)
    }
}
fn d(s: &'static str) -> D {
    print!("mk:{s} ");
    D(s)
}
fn p<T: std::fmt::Debug>(t: T) -> T {
    print!("{t:?} ");
    t
}
struct W {
    o: Option<D>,
    d: D,
    v: Vec<Option<D>>,
    t: (Option<D>, D),
    b: Box<D>,
    l: Vec<D>,
}
impl W {
    fn o(&mut self) -> &mut Option<D> {
        print!("o() ");
        &mut self.o
    }
    fn d(&mut self) -> &mut D {
        print!("d() ");
        &mut self.d
    }
    fn me(&mut self) -> &mut W {
        print!("me ");
        self
    }
    fn v(&mut self) -> &mut Vec<Option<D>> {
        print!("v() ");
        &mut self.v
    }
}
fn main() {
    let mut w = W { o: None, d: d("a"), v: vec![None, Some(d("v1"))], t: (Some(d("t0")), d("t1")), b: Box::new(d("b")), l: vec![d("l0"), d("l1")] };
    println!();
    *w.o() = Some(d("o1"));
    println!();
    *w.o() = Some(d("o2"));
    println!();
    *w.d() = d("a2");
    println!();
    w.me().o = None;
    println!();
    w.me().d = d("a3");
    println!();
    w.v()[p(1)] = Some(d("v2"));
    println!();
    w.me().t.0 = Some(d("t0b"));
    println!();
    w.me().t.1 = d("t1b");
    println!();
    *w.me().b = d("b2");
    println!();
    w.b = Box::new(d("b3"));
    println!();
    w.me().l[p(0)] = d("l0b");
    println!();
    let c = std::cell::RefCell::new(Some(d("c1")));
    *c.borrow_mut() = Some(d("c2"));
    println!();
    *w.v().last_mut().unwrap() = None;
    println!();
    if let Some(x) = w.v.first_mut() {
        *x = Some(d("f"));
    }
    println!();
    let mut o = Some(d("x"));
    let r = &mut o;
    *r = Some(d("y"));
    r.replace(d("z"));
    println!();
    (w.o, w.d) = (Some(d("p")), d("q"));
    println!();
    W { o: w.o, .. } = W { o: None, d: d("1"), v: vec![], t: (None, d("2")), b: Box::new(d("3")), l: vec![] };
    println!("end");
    for x in w.l.iter_mut() {
        *x = d("it");
    }
    println!();
    let mut vv = vec![d("m0"), d("m1")];
    let k = vv.len();
    vv[k - 1] = d("m2");
    println!();
    let mut a = [d("n0"), d("n1")];
    a[p(1)] = d("n2");
    println!();
    drop(a);
    println!();
    let mut e: Result<D, D> = Ok(d("ok"));
    e = Err(d("er"));
    println!();
    let _ = e;
    println!("fin");
}
