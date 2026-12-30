fn main() {
    let mut s = String::from("HELLO WORLD");
    unsafe {
        s[2..5].as_bytes_mut()[0] = b'x';
        let t = &mut s[6..];
        t.as_bytes_mut()[1] = b'y';
        println!("{t}");
        let (_, b) = s.split_at_mut(3);
        b[2..4].as_bytes_mut().copy_from_slice(b"..");
        b.as_bytes_mut().swap(0, 1);
        println!("{b}");
    }
    println!("{s}");
}
