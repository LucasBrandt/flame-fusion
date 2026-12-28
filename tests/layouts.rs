#![allow(dead_code)]
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::mem::{align_of, align_of_val, offset_of, size_of, size_of_val};
use std::rc::Rc;
use std::sync::Arc;

struct Reordered {
    a: u8,
    b: u64,
    c: u16,
    d: bool,
}
#[repr(C)]
struct InOrder {
    a: u8,
    b: u64,
    c: u16,
}
#[repr(C, packed)]
struct Packed {
    a: u8,
    b: u32,
    c: u16,
}
#[repr(align(64))]
struct CacheLine(u8);
#[repr(transparent)]
struct Meters(f64);
enum Shape {
    Circle(f64),
    Rect { w: f64, h: f64 },
    Dot,
}
enum Tree {
    Leaf(i32),
    Node(Box<Tree>, Box<Tree>),
}
struct ListNode<T> {
    value: T,
    next: Option<Box<ListNode<T>>>,
}
enum Fieldless {
    A,
    B,
    C,
}
enum Wide {
    Small = 1,
    Big = 70_000,
}
#[repr(u8)]
enum Byte {
    X(u32),
    Y,
}
enum Void {}
union Bits {
    i: u32,
    f: f32,
    wide: [u8; 6],
}
trait Speak {
    fn speak(&self);
}
fn report<T>(name: &str) {
    println!("{:<12} {:>3} {:>3} {:>3}", name, size_of::<T>(), align_of::<T>(), size_of::<Option<T>>());
}
struct Holder<T> {
    tag: u8,
    item: T,
}
impl<T> Holder<T> {
    fn bytes(&self) -> usize {
        size_of::<Self>() + size_of_val(&self.item) + self.tag as usize
    }
}
fn main() {
    report::<Reordered>("Reordered");
    report::<InOrder>("InOrder");
    report::<Packed>("Packed");
    report::<CacheLine>("CacheLine");
    report::<Meters>("Meters");
    report::<Shape>("Shape");
    report::<Tree>("Tree");
    report::<ListNode<u8>>("ListNode<u8>");
    report::<ListNode<String>>("ListNode<S>");
    report::<Fieldless>("Fieldless");
    report::<Wide>("Wide");
    report::<Byte>("Byte");
    report::<Void>("Void");
    report::<Bits>("Bits");
    report::<bool>("bool");
    report::<char>("char");
    report::<u128>("u128");
    report::<()>("()");
    report::<&u8>("&u8");
    report::<&str>("&str");
    report::<&[u16]>("&[u16]");
    report::<&Vec<u16>>("&Vec");
    report::<[u16; 3]>("[u16; 3]");
    report::<Box<i32>>("Box<i32>");
    report::<Box<[i32]>>("Box<[i32]>");
    report::<Box<dyn Speak>>("Box<dyn>");
    report::<Box<dyn Fn(i32) -> i32>>("Box<dyn Fn>");
    report::<fn(i32) -> i32>("fn");
    report::<*const u8>("*const u8");
    report::<Rc<String>>("Rc");
    report::<Arc<str>>("Arc<str>");
    report::<Vec<u8>>("Vec");
    report::<String>("String");
    report::<VecDeque<u8>>("VecDeque");
    report::<HashMap<u8, u8>>("HashMap");
    report::<BTreeMap<u8, u8>>("BTreeMap");
    report::<Cell<bool>>("Cell<bool>");
    report::<RefCell<u8>>("RefCell<u8>");
    report::<Option<Option<bool>>>("nested");
    report::<Result<u32, String>>("Result");
    report::<(u8, u32, u8)>("tuple");
    println!("{} {} {}", offset_of!(InOrder, a), offset_of!(InOrder, b), offset_of!(InOrder, c));
    println!("{} {} {}", offset_of!(Packed, a), offset_of!(Packed, b), offset_of!(Packed, c));
    println!("{} {}", offset_of!(Reordered, b), offset_of!(Reordered, a));
    println!("{}", Holder { tag: 1, item: Box::new(7u8) }.bytes());
    println!("{}", Holder { tag: 1, item: 7u8 }.bytes());
    println!("{}", Holder { tag: 1, item: vec![1u8] }.bytes());
    let (v, s, a) = (vec![1u16, 2, 3], "héllo", [1u32; 5]);
    println!("{} {} {} {}", size_of_val(&v), size_of_val(s), size_of_val(&a), size_of_val(&v[1..]));
    println!("{} {} {}", size_of_val(&s), size_of_val(&&a), align_of_val(&a));
    let b = Box::new([0u64; 4]);
    println!("{} {}", size_of_val(&b), size_of_val(&*b));
}
