// Which traits are in scope decides whose method it is.
use std::rc::Rc;

pub trait Own {
    fn deref(&self) -> &'static str {
        "ours"
    }
    fn borrow(&self) -> &'static str {
        "ours"
    }
    fn as_ref(&self) -> &'static str {
        "ours"
    }
}
impl Own for Rc<u8> {}
impl Own for Box<u8> {}
impl Own for u8 {}

trait Say {
    fn say(&self) -> String;
}
impl Say for u8 {
    fn say(&self) -> String {
        format!("std's, {}", self)
    }
}
impl Say for &'static str {
    fn say(&self) -> String {
        self.to_string()
    }
}

mod neither {
    use super::*;
    pub fn show() {
        let (a, b, c) = (Rc::new(1u8), Box::new(2u8), 3u8);
        println!("{} {} {}", a.deref().say(), b.deref().say(), c.deref().say());
        println!("{} {} {}", a.borrow().say(), b.borrow().say(), c.borrow().say());
        println!("{}", c.as_ref().say());
    }
}

mod std_s {
    use super::{Rc, Say};
    use std::ops::Deref;
    pub fn show() {
        let (a, b) = (Rc::new(1u8), Box::new(2u8));
        println!("{} {}", a.deref().say(), b.deref().say());
        let r: &u8 = a.as_ref();
        println!("{}", r.say());
    }
}

mod by_glob {
    use super::{Rc, Say};
    use std::ops::*;
    pub fn show() {
        let a = Rc::new(1u8);
        println!("{}", a.deref().say());
    }
}

mod both {
    use super::{Own, Rc, Say};
    use std::ops::*;
    pub fn show() {
        // A u8 has no `deref`, so the program's it is; with a Box both would be found.
        println!("{}", 3u8.deref().say());
    }
}

mod by_mut {
    use super::{Rc, Say};
    use std::borrow::*;
    use std::ops::*;
    trait Late {
        fn deref(&mut self) -> &'static str;
        fn borrow(&mut self) -> &'static str;
        fn neg(&mut self) -> &'static str;
        fn not(self) -> &'static str;
    }
    impl Late for Rc<u8> {
        fn deref(&mut self) -> &'static str {
            "ours"
        }
        fn borrow(&mut self) -> &'static str {
            "ours"
        }
        fn neg(&mut self) -> &'static str {
            "ours"
        }
        fn not(self) -> &'static str {
            "ours"
        }
    }
    pub fn show() {
        // `&self` comes before `&mut self`.
        let mut a = Rc::new(1u8);
        let r: &u8 = a.borrow();
        println!("{}", r.say());
        println!("{} {} {}", a.deref().say(), a.neg().say(), a.not().say());
    }
}

mod inner {
    use super::{Rc, Say};
    pub fn show() {
        let a = Rc::new(7u8);
        let r: &u8 = a.as_ref();
        println!("{}", r.say());
        {
            use super::Own;
            println!("{}", a.deref().say());
        }
        {
            use std::ops::Deref;
            println!("{}", a.deref().say());
        }
        {
            use std::borrow::*;
            let r: &u8 = a.borrow();
            println!("{}", r.say());
        }
    }
}

fn main() {
    neither::show();
    std_s::show();
    by_glob::show();
    both::show();
    by_mut::show();
    inner::show();
}
