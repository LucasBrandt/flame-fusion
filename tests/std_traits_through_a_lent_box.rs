// What a `Box<dyn Tr>`, and a borrow of one, asks of the object, and what it does by std's own way.
#![allow(warnings)]
use std::{
    any::*,
    fmt::Debug,
    io::{self, prelude::*, *},
};
struct R {
    d: Vec<u8>,
    at: usize,
    step: usize,
}
struct Q(R);
impl Read for R {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        print!("r{} ", b.len().min(99));
        if self.step == 0 {
            self.step = 2;
            return Err(io::Error::new(ErrorKind::Interrupted, "again"));
        }
        let n = b.len().min(self.step).min(self.d.len() - self.at);
        b[..n].copy_from_slice(&self.d[self.at..self.at + n]);
        self.at += n;
        if self.at > 7 {
            return Err(io::Error::other("full"));
        }
        Ok(n)
    }
}
fn rr(s: &str, step: usize) -> R {
    R {
        d: s.as_bytes().to_vec(),
        at: 0,
        step,
    }
}
struct C(Vec<u8>);
impl Read for C {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        Ok(0)
    }
}
impl BufRead for C {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        Ok(&self.0)
    }
    fn consume(&mut self, n: usize) {
        self.0.drain(..n);
    }
    fn read_line(&mut self, s: &mut String) -> io::Result<usize> {
        print!("line ");
        if self.0.len() < 2 {
            return Ok(0);
        }
        self.0.pop();
        self.0.pop();
        s.push_str("ln\n");
        Ok(3)
    }
    fn read_until(&mut self, x: u8, v: &mut Vec<u8>) -> io::Result<usize> {
        print!("until ");
        v.push(x);
        let n = self.0.len();
        self.0.clear();
        Ok(n.min(1))
    }
}
struct I2(i32, i32);
impl Iterator for I2 {
    type Item = i32;
    fn next(&mut self) -> Option<i32> {
        print!("m ");
        if self.0 < self.1 {
            self.0 += 1;
            Some(self.0 - 1)
        } else {
            None
        }
    }
    fn nth(&mut self, n: usize) -> Option<i32> {
        print!("nth{n} ");
        self.0 += n as i32;
        self.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        print!("sh ");
        let n = (self.1 - self.0).max(0) as usize;
        (n, Some(n))
    }
    fn count(self) -> usize {
        print!("cnt ");
        77
    }
    fn last(self) -> Option<i32> {
        print!("lst ");
        Some(88)
    }
    fn fold<B, F: FnMut(B, i32) -> B>(self, b: B, mut f: F) -> B {
        print!("fold ");
        f(b, 66)
    }
}
impl DoubleEndedIterator for I2 {
    fn next_back(&mut self) -> Option<i32> {
        print!("bk ");
        if self.0 < self.1 {
            self.1 -= 1;
            Some(self.1)
        } else {
            None
        }
    }
    fn nth_back(&mut self, n: usize) -> Option<i32> {
        print!("nb{n} ");
        self.1 -= n as i32;
        self.next_back()
    }
}
impl ExactSizeIterator for I2 {
    fn len(&self) -> usize {
        print!("len ");
        (self.1 - self.0).max(0) as usize
    }
}
trait Both: DoubleEndedIterator<Item = i32> + ExactSizeIterator {}
impl<T: DoubleEndedIterator<Item = i32> + ExactSizeIterator> Both for T {}
struct Own(u8);
impl Read for Own {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        if self.0 == 0 {
            return Ok(0);
        }
        self.0 -= 1;
        b[0] = b'a';
        Ok(1)
    }
    fn read_to_end(&mut self, b: &mut Vec<u8>) -> io::Result<usize> {
        b.extend(b"END");
        Ok(3)
    }
}
fn show<T: Debug>(x: T) {
    print!("{x:?} ");
}
fn both() -> Box<dyn Both> {
    Box::new(I2(0, 9))
}
fn it<T: Iterator<Item = i32>>(mut i: T) {
    show(i.size_hint());
    show(i.next());
    show(i.nth(1));
    show(i.fold(0, |a, b| a * 2 + b));
}
fn ends<T: DoubleEndedIterator<Item = i32> + ExactSizeIterator>(mut i: T) {
    show(i.len());
    show(i.next_back());
    show(i.nth_back(1));
    show(i.rfold(0, |a, b| a * 2 + b));
}
fn iterators() {
    let mut h = both();
    {
        let r = &mut h;
        show(r.last());
    }
    h = both();
    {
        let r = &mut h;
        show(r.count());
    }
    h = both();
    show(h.last());
    h = both();
    show(h.count());
    println!();
    let mut h = both();
    {
        let r = &mut h;
        show(r.fold(0, |a, b| a + b));
    }
    h = both();
    show(h.rfold(0, |a, b| a + b));
    println!();
    let mut h: Box<dyn Both> = Box::new(I2(0, 9).skip(2));
    {
        let r = &mut h;
        show(r.rfind(|x| x % 2 == 0));
        show(r.rfind(|x| x % 2 == 0));
        show(r.rev().last());
    }
    println!();
    let mut h = both();
    it(&mut *h);
    h = both();
    it(h);
    h = both();
    ends(&mut h);
    h = both();
    ends(h);
    println!();
    let mut h: Box<dyn Iterator<Item = i32>> = Box::new(I2(0, 9).step_by(3));
    show(h.sum::<i32>());
    h = Box::new(I2(0, 9).step_by(3));
    show((&mut h).sum::<i32>());
    h = Box::new(I2(0, 9).step_by(3));
    show((&mut h).any(|x| x > 4));
    println!();
}
fn readers() {
    let mut h: Box<dyn Read> = Box::new(rr("héllo", 3));
    let mut s = String::from("s");
    show(h.read_to_string(&mut s));
    show(&s);
    h = Box::new(rr("héllo", 3));
    let mut s = String::with_capacity(40);
    show(h.read_to_string(&mut s));
    show(s.capacity());
    println!();
    h = Box::new(BufReader::new(rr("héllo", 3)));
    show(h.read_to_string(&mut s));
    let mut s = String::new();
    h = Box::new(rr("héllo wide", 4));
    show(h.read_to_string(&mut s));
    show(s.capacity());
    println!();
    let mut h: Box<dyn BufRead> = Box::new(C(b"five5\nsix\nseven".to_vec()));
    show(h.skip_until(b'\n'));
    let mut s = String::new();
    show(h.read_line(&mut s));
    show(&s);
    show(h.read_to_string(&mut s));
    show(s);
    println!();
    let mut s = String::from("x");
    show(Own(3).read_to_string(&mut s));
    show(&s);
    show(BufReader::new(Own(3)).read_to_string(&mut s));
    show(&s);
    show(io::read_to_string(Own(2)).unwrap());
    let mut v = vec![];
    show((&mut Own(3)).chain(Own(1)).read_to_end(&mut v));
    show(v);
    show((&mut Own(3)).chain(Own(1)).read_to_string(&mut s));
    show(s);
    println!();
}
fn boxed<T: Any + ?Sized>(x: &T) -> bool {
    x.type_id() == TypeId::of::<Box<dyn Any>>()
}
fn by_path<T: Any>(x: &T) -> TypeId {
    Any::type_id(x)
}
fn types() {
    let mut h: Box<dyn Any> = Box::new(5);
    {
        let r = &mut h;
        show(boxed(r));
        show(boxed(&*r));
        show(boxed(&**r));
    }
    show(boxed(&h));
    show(boxed(h.as_ref()));
    println!();
    show(Any::type_id(&h) == TypeId::of::<Box<dyn Any>>());
    show(Any::type_id(&*h) == TypeId::of::<i32>());
    show(<dyn Any as Any>::type_id(&h) == TypeId::of::<i32>());
    show(Any::type_id(&5) == TypeId::of::<i32>());
    show(Some(&5).map(Any::type_id) == Some(TypeId::of::<i32>()));
    show(by_path(&h) == TypeId::of::<Box<dyn Any>>());
    show(by_path(&5) == TypeId::of::<i32>());
    println!();
    let h: Box<Box<dyn Any>> = Box::new(Box::new(5));
    show(h.type_id() == TypeId::of::<Box<Box<dyn Any>>>());
    show((*h).type_id() == TypeId::of::<Box<dyn Any>>());
    show((**h).type_id() == TypeId::of::<i32>());
    println!();
}
fn main() {
    iterators();
    readers();
    types();
}
