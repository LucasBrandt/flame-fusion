use std::cell::Cell;
use std::collections::{BTreeMap, HashMap, VecDeque};
#[derive(Debug)]
struct S {
    a: i32,
    b: String,
}
#[derive(Debug, Clone, Copy)]
struct C {
    a: i32,
}
fn eat<T>(_: T) {}
fn main() {
    let mut x = S {
        a: 1,
        b: "o".into(),
    };
    let p = &raw mut x;
    let y = x;
    x = S {
        a: 2,
        b: "n".into(),
    };
    unsafe {
        println!("1 {:?} {:?} {}", *p, y, std::ptr::eq(p, &x));
        (*p).a = 9;
    }
    println!("{:?} {:?}", x, y);
    let mut x = S {
        a: 1,
        b: "o".into(),
    };
    let p = &raw mut x;
    x = S {
        a: 2,
        b: "n".into(),
    };
    unsafe {
        println!("2 {:?} {}", *p, std::ptr::eq(p, &x));
        (*p).a = 9;
    }
    println!("{:?}", x);
    let mut x = C { a: 1 };
    let p = &raw mut x;
    let y = x;
    x = C { a: 2 };
    unsafe {
        println!("3 {:?} {:?} {}", *p, y, std::ptr::eq(p, &x));
        (*p).a = 9;
    }
    println!("{:?} {:?}", x, y);
    let mut x = HashMap::from([(1, 2)]);
    let p = &raw mut x;
    x = HashMap::from([(3, 4)]);
    unsafe {
        println!("4 {:?} {}", *p, std::ptr::eq(p, &x));
        (*p).insert(3, 9);
    }
    println!("{:?}", x);
    let mut x = Cell::new(5);
    let p = &raw const x;
    x = Cell::new(6);
    unsafe {
        println!("5 {:?} {}", *p, std::ptr::eq(p, &x));
        (*p).set(9);
    }
    println!("{:?}", x);
    let mut x = vec![1];
    let p = &raw mut x;
    eat(x);
    x = vec![2, 3];
    unsafe {
        println!("6 {:?} {}", *p, std::ptr::eq(p, &x));
        (*p).push(9);
    }
    println!("{:?}", x);
    let mut x = String::from("a");
    let p = &raw mut x;
    eat(x);
    x = String::from("b");
    unsafe {
        println!("7 {:?} {}", *p, std::ptr::eq(p, &x));
        (*p).push('!');
    }
    println!("{:?}", x);
    let mut x = [1, 2].iter().peekable();
    let p = &raw mut x;
    x = [3, 4].iter().peekable();
    unsafe {
        println!("8 {:?} {}", (*p).next(), std::ptr::eq(p, &x));
    }
    println!("{:?}", x.next());
    let mut x = BTreeMap::from([(1, 2)]);
    let p = &raw mut x;
    eat(x);
    x = BTreeMap::from([(3, 4)]);
    unsafe {
        println!("9 {:?} {}", *p, std::ptr::eq(p, &x));
    }
    println!("{:?}", x);
    let mut x = VecDeque::from([1]);
    let p = &raw mut x;
    let y = x;
    x = VecDeque::from([4]);
    unsafe {
        println!("10 {:?} {} {:?}", *p, std::ptr::eq(p, &x), y);
    }
    println!("{:?}", x);
    let mut t = (
        S {
            a: 1,
            b: "o".into(),
        },
        1,
    );
    let p = &raw mut t.0;
    let y = t.0;
    t.0 = S {
        a: 5,
        b: "n".into(),
    };
    unsafe {
        println!("11 {:?} {:?} {}", *p, y, std::ptr::eq(p, &t.0));
    }
}
