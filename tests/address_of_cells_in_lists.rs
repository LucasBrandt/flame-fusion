use std::cell::{Cell, UnsafeCell};
struct S { n: u32, c: Cell<u32>, t: (u16, Cell<u16>) }
fn main() {
    let u = UnsafeCell::new([S { n: 1, c: Cell::new(1), t: (1, Cell::new(1)) }, S { n: 2, c: Cell::new(2), t: (1, Cell::new(1)) }]);
    let b = u.get();
    let r = unsafe { &*b };
    println!("{}", r[1].c.as_ptr() as usize - b as usize);
    println!("{}", r[1].t.1.as_ptr() as usize - b as usize);
    println!("{}", r[1].t.1.as_ptr() as usize - &raw const r[1].n as usize);
    let c = (Cell::new(1u8), Cell::new(2u8));
    println!("{}", c.1.as_ptr() as usize - &raw const c as usize);
    let c = [Cell::new(1u8), Cell::new(2u8)];
    println!("{}", c[1].as_ptr() as usize - &raw const c as usize);
    println!("{}", unsafe { c[1].as_ptr().offset_from(c[0].as_ptr()) });
}
