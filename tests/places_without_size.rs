#[derive(Debug, Clone, Copy, PartialEq)] struct Z; #[repr(align(4))] #[derive(Debug)] struct A4; static FOO: A4 = A4;
fn f() -> &'static i32 { &7 }
fn main() {
  let ptr: *mut () = std::ptr::null_mut(); unsafe { *ptr = (); } let p1: *const () = std::ptr::null(); unsafe { let _p = *p1; }
  let p: *mut Z = std::ptr::NonNull::dangling().as_ptr(); unsafe { *p = Z; println!("{:?}", *p); p.write(Z); println!("{:?} {:?}", p.read(), std::ptr::read(p)); let r = &mut *p; *r = Z; println!("{:?}", r); println!("{:?}", std::ptr::replace(p, Z)); std::ptr::swap(p, p); }
  println!("{} {}", &() as *const () as usize, &A4 as *const A4 as usize); println!("{}", &Z as *const Z as usize); println!("{}", (&FOO as *const A4 as usize) % 4);
  let b = Box::new(()); println!("{:p} {}", &*b, &*b as *const () as usize); println!("{:p}", Box::<Z>::new(Z)); let e: Vec<u32> = vec![];
  println!("{}", std::ptr::eq(f(), f())); println!("{}", &0u8 as *const u8 == &0u8 as *const u8); println!("{}", &0u8 as *const u8 == &1u8 as *const u8); println!("{}", std::ptr::eq(&1i32, &1i32));
  let v = vec![(); 3]; println!("{:p} {:p}", &v[0], &v[2]); println!("{}", v.as_ptr() == unsafe { v.as_ptr().add(2) }); let z = [Z; 4]; println!("{}", std::ptr::eq(&z[0], &z[3]));
   let a: *const () = (&() as *const ()).wrapping_byte_add(2); println!("{:?}", a);
}
