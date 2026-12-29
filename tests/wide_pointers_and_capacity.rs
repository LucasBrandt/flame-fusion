// The same through without_provenance, and capacities no Rc has room for.
use std::fmt::Debug; use std::ptr; use std::rc::Rc; use std::sync::Arc;
fn main() {
    std::panic::set_hook(Box::new(|p| println!("{:?}", p.payload().downcast_ref::<String>().cloned().or(p.payload().downcast_ref::<&str>().map(|s| s.to_string())))));
    let s = ptr::slice_from_raw_parts(ptr::without_provenance::<i32>(0x100), 3); println!("{:?} {:?} {:p}", s, s as *mut [i32], s);
    let d = &mut 500 as &mut dyn Debug; let t = format!("{:?}", d as *mut dyn Debug); println!("{} {}", t.starts_with("Pointer { addr: 0x"), t.contains(", metadata: DynMetadata(0x"));
    let _ = std::panic::catch_unwind(|| Rc::<[u8]>::new_uninit_slice(isize::MAX as usize)); let _ = std::panic::catch_unwind(|| Arc::<[u8]>::new_uninit_slice(isize::MAX as usize)); let _ = std::panic::catch_unwind(|| Box::<[u8]>::new_uninit_slice(usize::MAX));
    let _ = std::panic::catch_unwind(|| Vec::<u64>::with_capacity(usize::MAX));
}
