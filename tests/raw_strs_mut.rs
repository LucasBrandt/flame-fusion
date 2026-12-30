fn main() {
    let mut s = String::from("hello world");
    let p: *mut str = s.as_mut_str();
    unsafe { (&mut *p).make_ascii_uppercase(); }
    println!("{s}");
    let q: *mut str = &mut s[2..5];
    unsafe { (&mut *q).make_ascii_lowercase(); println!("{}", &*q); println!("{}", (&*q).as_ptr() as usize - s.as_ptr() as usize); }
    let z = unsafe { std::str::from_utf8_unchecked_mut(std::slice::from_raw_parts_mut(s.as_mut_ptr().add(6), 5)) };
    z.make_ascii_lowercase();
    println!("{s}");
}
