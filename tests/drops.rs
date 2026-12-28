use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};

struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Pair {
    a: Noisy,
    b: Noisy,
}

struct Outer {
    name: String,
    inner: Pair,
}
impl Drop for Outer {
    fn drop(&mut self) {
        println!("outer {} going", self.name);
    }
}

enum Slot {
    Full(Noisy),
    Two { x: Noisy, y: Noisy },
    Empty,
}

fn make(s: &'static str) -> Noisy {
    println!("make {}", s);
    Noisy(s)
}

fn eat(n: Noisy) {
    println!("eating {}", n.0);
}

fn pass(n: Noisy) -> Noisy {
    n
}

fn early(flag: bool) -> i32 {
    let _a = Noisy("early-a");
    if flag {
        let _b = Noisy("early-b");
        return 1;
    }
    let _c = Noisy("early-c");
    2
}

fn maybe(flag: bool) {
    let x = Noisy("maybe");
    if flag {
        eat(x);
    }
    println!("end of maybe");
}

fn fails() -> Result<(), String> {
    let _g = Noisy("fails-guard");
    Err("bad".to_string())?;
    println!("not reached");
    Ok(())
}

trait Thing {
    fn hi(&self);
}
impl Thing for Noisy {
    fn hi(&self) {
        println!("hi from {}", self.0);
    }
}

#[derive(Debug)]
struct TreeNode {
    val: i32,
    parent: RefCell<Weak<TreeNode>>,
    kids: RefCell<Vec<Rc<TreeNode>>>,
}

impl Noisy {
    fn consume(self) -> usize {
        println!("consume {}", self.0);
        self.0.len()
    }
    fn len(&self) -> usize {
        self.0.len()
    }
}

fn main() {
    println!("-- order");
    {
        let _x = Noisy("1");
        let _y = Noisy("2");
        let _z = Noisy("3");
    }
    println!("-- shadow");
    {
        let v = Noisy("first");
        let v = Noisy(if v.0 == "first" { "second" } else { "?" });
        println!("have {}", v.0);
    }
    println!("-- underscore");
    {
        let _ = make("ignored");
        let _keep = make("kept");
        make("statement");
        println!("end");
    }
    println!("-- assign");
    {
        let mut v = make("old");
        println!("before");
        v = make("new");
        println!("after {}", v.0);
    }
    println!("-- moves");
    eat(make("arg"));
    let back = pass(make("round trip"));
    println!("got {}", back.0);
    drop(back);
    println!("-- control flow {} {}", early(true), early(false));
    maybe(true);
    maybe(false);
    println!("{:?}", fails());
    println!("-- fields");
    {
        let p = Pair {
            a: make("pa"),
            b: make("pb"),
        };
        let taken = p.a;
        println!("took {}", taken.0);
    }
    {
        let _o = Outer {
            name: "O".to_string(),
            inner: Pair {
                a: Noisy("oa"),
                b: Noisy("ob"),
            },
        };
    }
    println!("-- collections");
    {
        let mut v = vec![Noisy("v0"), Noisy("v1"), Noisy("v2"), Noisy("v3")];
        let last = v.pop();
        println!("popped {}", last.as_ref().unwrap().0);
        v.remove(0);
        println!("removed");
        v.truncate(1);
        println!("truncated");
        v.push(Noisy("v4"));
        for n in v {
            println!("visit {}", n.0);
            if n.0 == "v1" {
                break;
            }
        }
        println!("loop done");
    }
    {
        let mut m = HashMap::new();
        m.insert(1, Noisy("m1"));
        m.insert(1, Noisy("m2"));
        println!("replaced");
        if let Some(n) = m.remove(&1) {
            println!("removed {}", n.0);
        }
        println!("map done");
    }
    println!("-- enums");
    for s in vec![
        Slot::Full(Noisy("f")),
        Slot::Empty,
        Slot::Two {
            x: Noisy("x"),
            y: Noisy("y"),
        },
    ] {
        match s {
            Slot::Full(n) => println!("full {}", n.0),
            Slot::Two { x, .. } => println!("two {}", x.0),
            Slot::Empty => println!("empty"),
        }
        println!("next");
    }
    println!("-- options");
    {
        let mut o = Some(Noisy("o1"));
        let old = o.replace(Noisy("o2"));
        println!("replaced {}", old.is_some());
        drop(old);
        let t = o.take();
        println!("taken {} {}", t.is_some(), o.is_none());
        let n = std::mem::replace(&mut o, Some(Noisy("o3")));
        println!("{}", n.is_none());
    }
    println!("-- boxes and traits");
    {
        let things: Vec<Box<dyn Thing>> = vec![Box::new(Noisy("t1")), Box::new(Noisy("t2"))];
        for t in &things {
            t.hi();
        }
    }
    println!("-- temporaries");
    println!("len {}", make("tmp").len());
    let n = make("by value").consume();
    println!("n {}", n);
    match make("scrutinee").len() {
        9 => println!("nine"),
        _ => println!("other"),
    }
    println!("-- closures");
    {
        let c = Noisy("captured");
        let f = move || println!("in closure {}", c.0);
        f();
        f();
        println!("closure done");
    }
    {
        let c = Noisy("once");
        let f = move || drop(c);
        println!("before call");
        f();
        println!("after call");
    }
    println!("-- rc");
    {
        let a = Rc::new(Noisy("shared"));
        let b = Rc::clone(&a);
        println!("count {}", Rc::strong_count(&a));
        drop(a);
        println!("count {}", Rc::strong_count(&b));
    }
    let leaf = Rc::new(TreeNode {
        val: 3,
        parent: RefCell::new(Weak::new()),
        kids: RefCell::new(vec![]),
    });
    println!("parent {:?}", leaf.parent.borrow().upgrade().map(|p| p.val));
    {
        let branch = Rc::new(TreeNode {
            val: 5,
            parent: RefCell::new(Weak::new()),
            kids: RefCell::new(vec![Rc::clone(&leaf)]),
        });
        *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
        println!("parent {:?}", leaf.parent.borrow().upgrade().map(|p| p.val));
        println!(
            "{} {} {} {}",
            Rc::strong_count(&branch),
            Rc::weak_count(&branch),
            Rc::strong_count(&leaf),
            branch.kids.borrow().len()
        );
    }
    println!(
        "parent {:?} {}",
        leaf.parent.borrow().upgrade().map(|p| p.val),
        Rc::strong_count(&leaf)
    );
    println!("-- unwind");
    let r = std::panic::catch_unwind(|| {
        let _a = Noisy("unwind-a");
        let _b = Noisy("unwind-b");
        let v: Vec<i32> = vec![];
        println!("{}", v[0]);
    });
    println!("caught {}", r.is_err());
    let _end = Noisy("main");
}
