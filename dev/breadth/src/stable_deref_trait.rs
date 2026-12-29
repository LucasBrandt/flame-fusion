//# stable_deref_trait = "1"
use stable_deref_trait::{CloneStableDeref, StableDeref};
use std::rc::Rc;
struct Owning<O: StableDeref> { ptr: *const O::Target, owner: O }
impl<O: StableDeref> Owning<O> {
    fn new(owner: O) -> Self { Owning { ptr: &*owner, owner } }
    fn get(&self) -> &O::Target { unsafe { &*self.ptr } }
}
fn twice<T: CloneStableDeref>(t: &T) -> (T, T) { (t.clone(), t.clone()) }
fn main() {
    let o = Owning::new(vec![1, 2]);
    println!("{:?} {}", o.get(), o.owner.len());
    let o = Owning::new(Rc::new(5));
    println!("{} {}", o.get(), Rc::strong_count(&twice(&o.owner).0));
    println!("{}", Owning::new(String::from("x")).get());
}
