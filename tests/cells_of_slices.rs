// Cells of slices, and what becomes of a returned value when a parameter's destructor panics.
use std::cell::*;
struct D(&'static str, bool); impl Drop for D { fn drop(&mut self) { print!("[{}]", self.0); if self.1 && !std::thread::panicking() { panic!(); } } }
fn pick(c: bool, a: D, b: D) -> D { if c { a } else { b } }
fn local(a: D) -> D { let _x = D("x", true); a }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut a = [1, 2, 3]; let m: &mut [i32] = &mut a; let p = m as *mut [i32]; unsafe { (*p)[0] = 9; println!("{:?} {}", &*p, (&*p).len()); }
    let u: &UnsafeCell<[i32]> = &UnsafeCell::new([1, 2, 3]); let v: &mut [i32] = unsafe { &mut *u.get() }; v[0] = 5; v[2] = 4; println!("{:?}", unsafe { &mut *u.get() } == [5, 2, 4]);
    let c: &Cell<[i32]> = &Cell::new([1, 2, 3]); c.as_slice_of_cells()[1].set(8); println!("{}", c.as_slice_of_cells()[1].get()); println!("{:?}", unsafe { &*c.as_ptr() });
    let r: &RefCell<[i32]> = &RefCell::new([1, 2, 3]); r.borrow_mut()[1] = 7; println!("{:?} {:?}", r.borrow(), unsafe { &*r.as_ptr() });
    let r = std::panic::catch_unwind(|| { let _ = pick(true, D("a", false), D("b", true)); }); println!(" {}", r.is_err());
    let r = std::panic::catch_unwind(|| { let _ = pick(false, D("a", true), D("b", false)); }); println!(" {}", r.is_err());
    let r = std::panic::catch_unwind(|| { let _ = local(D("a", false)); }); println!(" {}", r.is_err());
    let r = std::panic::catch_unwind(|| { let v = { let _x = D("x", true); D("v", false) }; drop(v); }); println!(" {}", r.is_err());
    let r = std::panic::catch_unwind(|| { let _ = std::cmp::max_by_key(D("a", false), D("b", true), |d| if d.0 == "a" { 2 } else { 1 }); }); println!(" {}", r.is_err());
}
