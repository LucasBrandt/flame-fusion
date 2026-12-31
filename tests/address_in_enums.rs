#![allow(unused_assignments)]
#[derive(Debug)]
enum E { A(i32, u8), #[allow(dead_code)] B }
#[derive(Debug)]
struct In { x: i32, l: [u8; 2] }
#[derive(Debug)]
struct Out { i: In, o: Option<i32>, t: (i32, In), s: String }
fn variables() {
    let mut o = Some(5);
    let p: *const i32 = match &o { Some(x) => x, None => return };
    o = Some(6);
    println!("{} {o:?}", unsafe { *p });
    let mut e = E::A(1, 2);
    let p: *const i32 = match &e { E::A(x, _) => x, _ => return };
    e = E::A(3, 4);
    println!("{} {e:?}", unsafe { *p });
    let mut o = Some(5);
    let q = &raw const o;
    o = Some(7);
    println!("{:?} {o:?}", unsafe { *q });
    let mut o = Some(5);
    let p: *mut i32 = o.as_mut().unwrap();
    o = Some(7);
    unsafe { *p = 8 };
    println!("{o:?}");
    let mut o = Some(String::from("x"));
    let p: *const String = o.as_ref().unwrap();
    o = Some(String::from("yy"));
    println!("{} {o:?}", unsafe { &*p });
    // A copy stays what it is.
    let mut o = Some((1, 2));
    let a = o;
    let p: *const i32 = match &a { Some((x, _)) => x, None => return };
    let q: *const i32 = match &o { Some((x, _)) => x, None => return };
    o = Some((3, 4));
    unsafe { println!("{} {} {a:?} {o:?}", *p, *q); }
    // What it lends has nothing to do with it.
    let (s, t) = ((1, 2), (3, 4));
    let p = &raw const s.0;
    let mut o = Some(&s);
    println!("{:?} {}", o.as_ref().map(|x| x.0), unsafe { *p });
    o = Some(&t);
    println!("{o:?} {}", unsafe { *p });
    // What has left it neither.
    let mut o = Some(Box::new((5, String::from("five"))));
    let q = &raw const o;
    let kept = match o { Some(b) => b, None => return };
    let p = &raw const kept.1;
    o = Some(Box::new((6, String::from("six"))));
    unsafe { println!("{} {kept:?} {:?}", *p, *q); }
}
fn fields() {
    let mk = |n: i32| Out { i: In { x: n, l: [n as u8; 2] }, o: Some(n), t: (n, In { x: n, l: [n as u8; 2] }), s: n.to_string() };
    let mut s = mk(1);
    let a = &raw const s.i.x;
    let b = &raw const s.i.l[1];
    let c = &raw const s.t.1.x;
    let d = &raw const s.s;
    let e: *const i32 = s.o.as_ref().unwrap();
    let f = &raw const s.t.0;
    let g = &raw const s.i;
    s = mk(2);
    unsafe { println!("{} {} {} {}", *a, *b, *c, *d); }
    unsafe { println!("{} {:?}", *f, *g); }
    unsafe { println!("{}", *e); }
    s.i = In { x: 3, l: [3; 2] };
    s.t = (4, In { x: 4, l: [4; 2] });
    unsafe { println!("{} {} {} {}", *a, *b, *c, *d); }
    unsafe { println!("{} {:?}", *f, *g); }
    s.o = Some(5);
    unsafe { println!("{}", *e); }
    println!("{s:?}");
}
fn main() {
    variables();
    fields();
}
