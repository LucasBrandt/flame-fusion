// A clone of a tuple that fails half way drops what it has already, the last one first; and copies of arrays of
// numbers, however deep, are copies.
use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};

thread_local!(static LEFT: Cell<i32> = Cell::new(0));

#[derive(Debug)]
struct D(i32);

impl Clone for D {
    fn clone(&self) -> D {
        if LEFT.with(|l| l.replace(l.get() - 1)) == 0 {
            panic!("no clone of {}", self.0);
        }
        println!("clone {}", self.0);
        D(self.0 + 100)
    }
}

impl Drop for D {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn attempt<T: Clone>(x: &T, n: i32) {
    LEFT.with(|l| l.set(n));
    let r = catch_unwind(AssertUnwindSafe(|| {
        let _y = x.clone();
        println!("made");
    }));
    println!("{}", r.is_ok());
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Grid {
    cells: [[u8; 3]; 2],
    floats: [f64; 2],
    pairs: [(u8, i32); 2],
}

fn main() {
    let two = (D(1), D(2));
    let three = (D(3), D(4), D(5));
    let four = (D(6), 7, D(8), (D(9), D(10)));
    for n in 0..5 {
        println!("-- {}", n);
        attempt(&two, n);
        attempt(&three, n);
        attempt(&four, n);
    }
    let a = Grid { cells: [[1, 2, 3], [4, 5, 6]], floats: [0.5, 1.5], pairs: [(1, 2), (3, 4)] };
    let mut b = a;
    b.cells[1][0] = 40;
    b.floats[0] = 2.5;
    b.pairs[1].1 = 44;
    println!("{:?}\n{:?}", a, b);
    let mut c = b;
    let old = std::mem::replace(&mut c, a);
    c.cells[0][2] = 30;
    c.pairs[0].0 = 11;
    println!("{:?}\n{:?}\n{:?}", a, old, c);
    let mut list = vec![a.cells; 2];
    list[0][0][0] = 99;
    let mut more = list.clone();
    more[1][1][1] = 98;
    println!("{:?} {:?} {}", list, more, a.cells == list[1]);
}
