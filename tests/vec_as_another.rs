// A Vec<MaybeUninit<T>> as a Vec<T>, by value and by reference: the same list, whatever is done to it.
use std::mem::{self, MaybeUninit};
struct Loud(i32);
impl Drop for Loud { fn drop(&mut self) { println!("drop {}", self.0); } }
struct Bag<T> { items: Vec<MaybeUninit<T>> }
impl<T> Bag<T> {
    fn new(all: Vec<T>) -> Self { Bag { items: all.into_iter().map(MaybeUninit::new).collect() } }
    fn into_vec(self) -> Vec<T> { let mut me = mem::ManuallyDrop::new(self); let items = mem::take(&mut me.items); unsafe { mem::transmute(items) } }
}
impl<T> Drop for Bag<T> { fn drop(&mut self) { let items: &mut Vec<T> = unsafe { mem::transmute(&mut self.items) }; println!("bag {}", items.len()); items.clear(); } }
fn main() {
    let v: Vec<i32> = Bag::new(vec![3, 1, 2]).into_vec(); println!("{:?} {}", v, v.iter().sum::<i32>());
    drop(Bag::new(vec![String::from("a"), String::from("b")]));
    drop(Bag::new(vec![Loud(1), Loud(2)]));
    let v = Bag::new(vec![Loud(3), Loud(4)]).into_vec(); println!("{}", v.len()); drop(v);
    let mut raw: Vec<MaybeUninit<u16>> = vec![MaybeUninit::new(5), MaybeUninit::new(6)];
    { let w: &mut Vec<u16> = unsafe { mem::transmute(&mut raw) }; w.push(7); w[0] = 9; w.swap(0, 1); println!("{:?}", w); }
    println!("{} {}", raw.len(), unsafe { raw[1].assume_init() });
    let mut gap: Vec<MaybeUninit<Loud>> = Vec::with_capacity(3); let p = gap.as_mut_ptr();
    unsafe { (*p.add(1)).write(Loud(8)); (*p.add(2)).write(Loud(9)); gap.set_len(3); }
    { let g: &mut Vec<Loud> = unsafe { mem::transmute(&mut gap) }; println!("{}", g[2].0); g.truncate(2); g.truncate(1); } println!("{}", gap.len());
    let s: &Vec<u16> = unsafe { mem::transmute(&raw) }; println!("{:?}", s);
}
