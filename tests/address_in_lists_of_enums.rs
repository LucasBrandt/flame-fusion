use std::cell::{Cell, UnsafeCell};
type E = Option<(Cell<u32>, Cell<u8>)>;
fn two(n: u32) -> E { Some((Cell::new(n), Cell::new(n as u8))) }
fn main() {
    let u = UnsafeCell::new([two(1), two(2)]);
    unsafe {
        let p = match &(*u.get())[1] { Some((c, _)) => c.as_ptr(), None => return };
        (*u.get())[1] = two(3);
        println!("{}", *p);
        *u.get() = [two(4), two(5)];
        println!("{}", *p);
    }
    let t = UnsafeCell::new((1u8, two(1)));
    unsafe {
        let p = match &(*t.get()).1 { Some((c, _)) => c.as_ptr(), None => return };
        (*t.get()).1 = two(3);
        println!("{}", *p);
    }
    // a list that is written anew, with somebody at its items, and enums in lists of lists
    let l = UnsafeCell::new([1u16, 2, 3]);
    let m = UnsafeCell::new([[two(1), None], [two(2), two(3)]]);
    unsafe {
        let p = (l.get() as *mut u16).add(2);
        *l.get() = [4, 5, 6];
        println!("{}", *p);
        *p = 9;
        println!("{:?}", *l.get());
        let q = match &(*m.get())[1][0] { Some((_, c)) => c.as_ptr(), None => return };
        (*m.get())[1] = [two(7), None];
        println!("{}", *q);
        let i = 1;
        (*m.get())[i][i - 1] = two(8);
        println!("{}", *q);
        *q = 80;
        println!("{:?}", *m.get());
    }
}
