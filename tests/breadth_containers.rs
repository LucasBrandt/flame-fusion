use std::sync::Arc;
#[repr(C)] struct Entry { next: std::cell::Cell<*const Entry>, n: u32 }
#[repr(C)] struct Local { entry: Entry, name: String }
#[repr(C)] struct Tail { x: u64, entry: Entry }
fn entry_of(l: &Local) -> &Entry { unsafe { &*(l as *const Local).cast::<Entry>() } }
fn element_of(e: &Entry) -> &Local { unsafe { &*(e as *const Entry).cast::<Local>() } }
fn tail_of(e: &Entry) -> &Tail { unsafe { &*(e as *const Entry).cast::<u8>().sub(std::mem::offset_of!(Tail, entry)).cast::<Tail>() } }
fn main() {
    let l = Box::new(Local { entry: Entry { next: std::ptr::null::<Entry>().into(), n: 4 }, name: "abc".into() });
    let e = entry_of(&l);
    println!("{} {}", e.n, element_of(e).name);
    let m = Local { entry: Entry { next: (e as *const Entry).into(), n: 5 }, name: "second".into() };
    let mut p: *const Entry = entry_of(&m);
    while !p.is_null() { let e = unsafe { &*p }; println!("{} {}", e.n, element_of(e).name); p = e.next.get(); }
    let t = Tail { x: 77, entry: Entry { next: std::ptr::null::<Entry>().into(), n: 1 } };
    println!("{}", tail_of(&t.entry).x);
    let a = Arc::new(5); let r = &a; let q = Arc::as_ptr(r); println!("{}", unsafe { *q });
}
