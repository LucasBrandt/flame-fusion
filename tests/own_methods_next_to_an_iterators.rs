use std::borrow::*;
use std::collections::hash_map::DefaultHasher;
use std::hash::*;
use std::ops::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct V(i32);
impl V {
    fn map(self, _: i32) -> String {
        "OWN map".into()
    }
    fn count(self) -> String {
        "OWN count".into()
    }
    fn hash(self, _: &mut DefaultHasher) -> String {
        "OWN hash".into()
    }
    fn borrow(self) -> String {
        "OWN borrow".into()
    }
    fn to_owned(self) -> String {
        "OWN owned".into()
    }
    fn into(self) -> String {
        "OWN into".into()
    }
    fn lt(self, _: &V) -> String {
        "OWN lt".into()
    }
    fn cmp(self, _: &V) -> String {
        "OWN cmp".into()
    }
    fn min(self, _: V) -> String {
        "OWN min".into()
    }
    fn add(self, o: V) -> V {
        V(self.0 + o.0)
    }
    fn as_ref(self) -> String {
        "OWN as_ref".into()
    }
    fn len(self) -> i32 {
        7
    }
}
impl Iterator for V {
    type Item = i32;
    fn next(&mut self) -> Option<i32> {
        self.0 += 1;
        if self.0 > 5 {
            None
        } else {
            Some(self.0)
        }
    }
}
struct N(i32);
impl N {
    fn clone(self) -> i32 {
        self.0
    }
    fn eq(self, _: &N) -> i32 {
        4
    }
    fn len(self) -> i32 {
        5
    }
    fn max(self, _: N) -> i32 {
        6
    }
    fn into_iter(self) -> i32 {
        9
    }
    fn cmp(&mut self, _: &N) -> i32 {
        10
    }
}
fn a() {
    let v = V(1);
    let r = &v;
    println!("{:?}", r.map(1));
    println!("{:?}", r.count());
    println!("{:?}", r.to_owned());
    println!("{:?}", r.lt(&V(3)));
    println!("{:?}", r.cmp(&V(3)));
    println!("{:?}", r.min(&V(0)));
    println!("{:?}", r.add(V(1)));
    println!("{:?}", r.as_ref());
    println!("{:?}", r.len());
    let mut h = DefaultHasher::new();
    println!("{:?}", r.hash(&mut h));
    let b: &V = r.borrow();
    println!("{:?}", b);
}
fn b() {
    let mut v = V(1);
    let r = &mut v;
    println!("{:?}", r.map(|x| x + 1).collect::<Vec<_>>());
    println!("{:?}", v);
    v = V(2);
    let r = &mut v;
    println!("{:?}", r.count());
    println!("{:?}", v);
    println!("{:?}", v.count());
    println!("{}", v.map(3));
}
fn c() {
    println!("{}", N(1).clone());
    println!("{}", N(1).eq(&N(1)));
    println!("{}", N(1).len());
    println!("{}", N(1).max(N(1)));
    println!("{}", N(1).into_iter());
    println!("{}", N(1).cmp(&N(1)));
    let b = Box::new(N(3));
    println!("{}", b.clone());
    println!("{}", Box::new(N(1)).into_iter());
    let v = vec![N(1)];
    println!("{}", v.into_iter().next().unwrap().len());
}
fn d() {
    let l = vec![V(1), V(2)];
    println!("{:?}", l.iter().map(|v| v.len()).collect::<Vec<_>>());
    println!("{:?}", l.iter().map(|v| v.to_owned()).collect::<Vec<_>>());
    println!("{:?}", l[0].to_owned());
    println!("{:?}", l[0].lt(&l[1]));
    for v in &l {
        println!("{:?} {:?}", v.lt(&V(0)), v.count());
    }
    let o = Some(V(3));
    println!("{:?}", o.as_ref().map(|v| v.to_owned()));
    println!("{:?}", o.unwrap().min(V(1)));
}
fn main() {
    a();
    b();
    c();
    d();
}
