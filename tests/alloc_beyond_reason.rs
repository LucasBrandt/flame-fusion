// More than there can be: a null pointer, and what was there stays.
use std::alloc::*;

fn first_byte_is(s: &str, i: usize) -> Option<&'static str> {
    // `as_bytes()` of a text whose address somebody wants, one byte at a time.
    match s.as_bytes().get(i) {
        Some(b'A'..=b'Z') | Some(b'-') => Some("upper"),
        Some(b'0'..=b'9') => Some("digit"),
        Some(&b) if b == s.as_bytes()[0] => Some("the first again"),
        Some(_) => Some("other"),
        None => None,
    }
}

fn main() {
    unsafe {
        for shift in [30, 46, 47, 50, 60] {
            let l = Layout::from_size_align(1usize << shift, 8).unwrap();
            let p = alloc(l);
            println!("{} {}", shift, p.is_null());
            if !p.is_null() {
                p.add((1 << shift) - 1).write(1);
                dealloc(p, l);
            } else {
                println!("zeroed {}", alloc_zeroed(l).is_null());
            }
            let small = Layout::new::<u64>();
            let q = alloc(small) as *mut u64;
            q.write(7);
            let p = realloc(q as *mut u8, small, 1 << shift) as *mut u64;
            println!("{} {} {}", shift, p.is_null(), if p.is_null() { *q } else { *p });
        }
    }
    let text = String::from("aB3a-é");
    let whole = (if text.len() > 3 { &text } else { "" }).as_bytes().len();
    println!("{} {}", whole, text.as_bytes().is_empty());
    for i in 0..text.as_bytes().len() + 1 {
        println!("{:?}", first_byte_is(&text, i));
    }
    println!("{}", (if whole > 3 { &text[1..] } else { "" }).as_bytes()[1]);
    println!("{:?} {:?}", text.as_bytes().first(), text[7..].as_bytes().last());
    unsafe { println!("{}", *text.as_ptr().add(2) == *text.as_bytes().get(2).unwrap()) };
}
