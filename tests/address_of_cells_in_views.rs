use std::cell::Cell;
fn add(c: &Cell<u8>) -> usize { c.set(c.get() + 1); c.as_ptr() as usize }
fn main() {
    let mut a = [1u8, 2, 3, 4];
    let b = a.as_ptr() as usize;
    let c = Cell::from_mut(&mut a[..]).as_slice_of_cells();
    println!("{}", add(&c[2]) - b);
    println!("{}", c[1].as_ptr() as usize - b);
    println!("{:?}", c.get(3).zip(c.get(0)).map(|(x, y)| (x.get(), y.get(), add(x) - b)));
    for x in c { x.set(x.get() * 2); }
    unsafe { *c[0].as_ptr() += 10; }
    c.swap_with_check();
    println!("{:?}", a);
    println!("{}", unsafe { a.as_ptr().add(2).read() });
}
trait X { fn swap_with_check(&self); }
impl X for [Cell<u8>] { fn swap_with_check(&self) { self[1].swap(&self[2]); } }
