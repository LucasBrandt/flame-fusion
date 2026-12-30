fn main() {
    let mut s = String::from("HELLO WORLD");
    unsafe {
        let (_, b) = s.split_at_mut(3);
        println!("{b}");
        b[2..4].as_bytes_mut().copy_from_slice(b"..");
        println!("{b}");
    }
    println!("{s}");
    { let t = &mut s[2..5]; t.make_ascii_lowercase(); let u = &mut t[1..]; u.make_ascii_uppercase(); println!("{t}"); }
    println!("{s}");
}
