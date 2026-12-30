#![allow(warnings)]
// Fields that Ruby has other plans for, next to those that would take their place.
use std::ops::{Index, IndexMut};

#[derive(Debug, Clone, PartialEq, Default)]
struct A { _1: i32, _2: String, _9: Vec<i32>, _1_: i32 }
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct B { _0: i32, _1: i32, __1: i32 }
#[derive(Debug, Clone, PartialEq)]
struct C { class: i32, class_: i32, class__: String, r#end: i32, end_: i32 }
#[allow(non_snake_case)]
#[derive(Debug, Clone)]
struct D { X: i32, _X: i32, __X: i32, x: i32 }
#[derive(Debug, Clone, PartialEq)]
enum E { V { _1: i32, _3: i32, _3_: i32 }, W { nil: i32, nil_: i32 } }
#[derive(Debug, Clone, Copy)]
struct T(i32, i32);

fn f(_1: i32) -> i32 {
    let _2 = _1 + 1;
    let class = 1;
    let class_ = 2;
    let _0 = 7;
    [_2, _1].iter().map(|_1| _1 * 10 + class).sum::<i32>() + class_ + _0
}

// `list.index(i)` next to an `Index` of the program's own.
struct Id(usize);
impl<T> Index<Id> for Vec<T> {
    type Output = T;
    fn index(&self, i: Id) -> &T { &self[i.0 + 1] }
}
impl<T> IndexMut<Id> for Vec<T> {
    fn index_mut(&mut self, i: Id) -> &mut T { &mut self[i.0 + 1] }
}
struct Names { names: Vec<String>, sizes: Vec<i32> }
impl Index<Id> for Names {
    type Output = String;
    fn index(&self, i: Id) -> &String { self.names.index(i.0) }
}
impl Index<u8> for Names {
    type Output = i32;
    fn index(&self, i: u8) -> &i32 { self.sizes.index(i as usize) }
}
impl IndexMut<u8> for Names {
    fn index_mut(&mut self, i: u8) -> &mut i32 { self.sizes.index_mut(i as usize) }
}

fn main() {
    let mut a = A { _1: 1, _2: "x".into(), _9: vec![1], _1_: 50 };
    a._1 += 2;
    a._9.push(3);
    { let r = &mut a._1; *r += 1; }
    a._1_ -= a._1;
    println!("{:?} {} {}", a, a.clone()._1, a == a.clone());
    let A { _1, _2, _9, _1_: other } = a;
    println!("{_1} {_2} {_9:?} {other} {}", f(3));
    let b = B { _0: 0, _1, __1: 3 };
    let mut c = b;
    c._1 = 9;
    c._0 = 8;
    println!("{b:?} {c:?} {}", b < c);
    let mut c = C { class: 1, class_: 2, class__: "3".to_string(), end: 4, end_: 5 };
    c.class_ *= 10;
    c.class__.push('!');
    let add = move |n: i32| n + c.class_ + c.end;
    println!("{} {:?}", add(1), c.class__);
    let d = D { X: 1, _X: 2, __X: 3, x: 4 };
    let D { X: p, _X: q, .. } = d.clone();
    println!("{:?} {} {p} {q}", d, d.X * 1000 + d._X * 100 + d.__X * 10 + d.x);
    for e in [E::V { _1: 4, _3: 5, _3_: 6 }, E::W { nil: 7, nil_: 8 }] {
        match &e {
            E::V { _1, _3, _3_ } => println!("{} {e:?}", _1 * 100 + _3 * 10 + _3_),
            E::W { nil, nil_ } => println!("{} {e:?}", nil * 10 + nil_),
        }
    }
    let mut t = T(1, 2);
    t.0 += 1;
    println!("{:?} {}", t, t.0 * t.1);

    let mut n = Names { names: vec!["a".into(), "b".into()], sizes: vec![1, 2] };
    n[1u8] += 5;
    *n.index_mut(0u8) = 7;
    println!("{} {} {}", n[Id(1)], n[1u8], n.index(0u8));
    *n.names.index_mut(0) = "c".to_string();
    n.names.index_mut(Id(0)).push('d');
    println!("{} {:?} {:?} {}", n.names.index(0), n.names.index(0..1), n.names.index(Id(0)), n.names[Id(0)]);
    let f = same::F { _2: 10, class: 20, next: 30 };
    println!("{} {} {} {} {} {} {}", f._2, f._2(), f.class, f.class_(), f.class(), f.next, f.next_());
    println!("{:?} {}", [1, 2, 3].index(1..), "text".to_string().index(..2));
}

mod same {
    #[derive(Debug)]
    pub struct F { pub _2: i32, pub class: i32, pub next: i32 }
    impl F {
        pub fn _2(&self) -> i32 { self._2 + 1 }
        pub fn class_(&self) -> i32 { self.class + 2 }
        pub fn class(&self) -> i32 { self.class + 3 }
        pub fn next_(&self) -> i32 { self.next + 4 }
    }
}
