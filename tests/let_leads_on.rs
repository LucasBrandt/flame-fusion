use std::cell::RefCell;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;
#[derive(Debug, Clone, PartialEq)]
enum Bar { Present(u32, String), Absent }
#[derive(Debug, Clone, PartialEq)]
struct Pair(u32, (u8, String));
struct Foo<T>(T, u32);
impl<T> Deref for Foo<T> { type Target = T; fn deref(&self) -> &T { println!("deref"); &self.0 } }
impl<T> DerefMut for Foo<T> { fn deref_mut(&mut self) -> &mut T { println!("deref_mut"); self.1 += 1; &mut self.0 } }
fn set(foo: &mut Foo<Bar>, value: u32) {
    let Bar::Present(z, s): &mut Bar = foo else { println!("absent"); return };
    *z = value;
    s.push('!');
}
fn get(foo: &Foo<Bar>) -> Option<&str> {
    let Bar::Present(_, s): &Bar = foo else { return None };
    Some(s)
}
fn change(foo: &mut Foo<Pair>) {
    let Pair(n, (b, text)): &mut Pair = foo;
    *n += 1; *b += 2; text.push('?');
    let Pair(n, _): &Pair = foo;
    println!("{n}");
    let &mut Pair(n, _): &mut Pair = foo;
    println!("{n}");
    let &Pair(n, (b, _)): &Pair = &*foo;
    println!("{n} {b}");
}
fn main() {
    let mut foo = Foo(Bar::Present(1, "a".into()), 0);
    set(&mut foo, 42);
    println!("{:?} {:?} {}", foo.0, get(&foo), foo.1);
    foo.0 = Bar::Absent;
    set(&mut foo, 43);
    println!("{:?} {:?} {}", foo.0, get(&foo), foo.1);
    let mut p = Foo(Pair(1, (2, "x".into())), 0);
    change(&mut p);
    println!("{:?} {}", p.0, p.1);
    let rc = Rc::new(Pair(5, (6, "rc".into())));
    let Pair(a, (b, c)): &Pair = &rc;
    println!("{a} {b} {c}");
    let cell = RefCell::new(Pair(5, (6, "cell".into())));
    { let mut guard = cell.borrow_mut(); let Pair(a, (_, c)): &mut Pair = &mut guard; *a += 1; c.push('+'); }
    println!("{:?}", cell);
    let mut b = Box::new(Bar::Present(3, "box".into()));
    if let Bar::Present(n, _) = &mut *b { *n = 4 }
    let Bar::Present(n, s): &mut Bar = &mut b else { unreachable!() };
    *n += 1; s.push('b');
    println!("{b:?}");
}
