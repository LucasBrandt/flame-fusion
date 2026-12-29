// Types of the program with names that std has too, in a program that looks at memory.
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Global {
    id: u32,
}

#[derive(Debug)]
struct System<T> {
    parts: Vec<T>,
}

trait GlobalAlloc {
    fn alloc(&self) -> String;
}

impl GlobalAlloc for Global {
    fn alloc(&self) -> String {
        format!("global {}", self.id)
    }
}

impl<T: fmt::Debug> GlobalAlloc for System<T> {
    fn alloc(&self) -> String {
        format!("system {:?}", self.parts)
    }
}

fn main() {
    let mut g = Global { id: 7 };
    let p = &mut g.id as *mut u32;
    unsafe {
        *p.add(0) += 1;
        println!("{}", p.read());
    }
    let s = System { parts: vec![g, Global { id: 2 }] };
    println!("{} {}", g.alloc(), s.alloc());
    println!("{} {}", std::mem::size_of::<Global>(), std::mem::size_of::<System<u8>>());
    let all: Vec<Box<dyn GlobalAlloc>> = vec![Box::new(g), Box::new(s)];
    for a in &all {
        println!("{}", a.alloc());
    }
}
