// A slice of numbers goes to a Hasher in one piece, one of Boxes, references or Wrappings of numbers one by one.
use std::collections::hash_map::DefaultHasher;
use std::collections::VecDeque;
use std::hash::{Hash, Hasher};
use std::num::{NonZeroU8, Saturating, Wrapping};
use std::rc::Rc;
use std::sync::Arc;

struct Log(Vec<String>);
impl Hasher for Log {
    fn finish(&self) -> u64 { self.0.len() as u64 }
    fn write(&mut self, bytes: &[u8]) { self.0.push(format!("{:?}", bytes)) }
    fn write_i32(&mut self, n: i32) { self.0.push(format!("i32 {}", n)) }
    fn write_u8(&mut self, n: u8) { self.0.push(format!("u8 {}", n)) }
}

#[derive(Hash)]
struct Both { plain: Vec<i32>, boxed: Vec<Box<i32>>, deeper: Box<[Box<Box<u8>>]> }

fn log<T: Hash + ?Sized>(what: &str, t: &T) {
    let mut h = Log(Vec::new());
    t.hash(&mut h);
    let mut d = DefaultHasher::new();
    t.hash(&mut d);
    println!("{}: {} {:016x}", what, h.0.join(", "), d.finish());
}

fn main() {
    let first = Box::new(5);
    let place: *const i32 = &*first;
    let moved = first;
    println!("{}", place == &*moved as *const i32); // (so this is a program in which a Box of a number is an object)
    log("i32", &vec![1, 2]);
    log("u8", &[1u8, 2]);
    log("slice", &[1u8, 2][..]);
    log("box", &vec![Box::new(1), Box::new(2)]);
    log("box u8", &[Box::new(1u8), Box::new(2)]);
    log("rc", &vec![Rc::new(1), Rc::new(2)]);
    log("arc", &vec![Arc::new(1), Arc::new(2)]);
    log("ref", &vec![&1, &2]);
    log("refs", &[&&1u8, &&2]);
    log("wrapping", &vec![Wrapping(1), Wrapping(2)]);
    log("saturating", &vec![Saturating(1), Saturating(2)]);
    log("nonzero", &vec![NonZeroU8::new(1).unwrap(), NonZeroU8::new(2).unwrap()]);
    log("deque", &VecDeque::from([1, 2]));
    log("both", &Both { plain: vec![1, 2], boxed: vec![Box::new(1), Box::new(2)], deeper: Box::new([Box::new(Box::new(1)), Box::new(Box::new(2))]) });
    log("bool", &vec![true, false]);
    log("box of boxes", &vec![vec![Box::new(1)], vec![]]);
}
