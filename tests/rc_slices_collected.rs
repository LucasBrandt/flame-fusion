// What is collected into an Rc<[T]> or an Arc<[T]> is dropped with it.
use std::rc::Rc; use std::sync::Arc;
struct D(u32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
fn a() -> Rc<[D]> { vec![D(1), D(2)].into() }
fn main() {
    a(); println!("| stmt"); { let _x = a(); } println!("| let"); let _ = a(); println!("| _");
    [D(1), D(2)].into_iter().collect::<Rc<[_]>>(); println!("| collect");
    { let _x = [D(1), D(2)].into_iter().collect::<Rc<[_]>>(); } println!("| collect let");
    { let _x: Arc<[D]> = [D(1), D(2)].into_iter().collect(); } println!("| arc");
    drop(vec![D(3)].into_iter().collect::<Rc<[_]>>()); println!("| drop");
    let y = [D(1), D(2)].into_iter().collect::<Rc<[_]>>(); let z = y.clone(); drop(y); println!("| one left"); drop(z); println!("| none");
}
