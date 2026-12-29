// stdin in turns: bytes, lines, whole buffers, and what is left.
use std::io::*;

fn main() {
    let mut b = [0u8; 3];
    println!("{:?} {:?}", stdin().read(&mut b), b);
    let mut s = String::new();
    println!("{:?} {:?}", stdin().read_line(&mut s), s);
    println!("{:?}", stdin().lock().fill_buf().map(|b| b[0]));
    let mut v = vec![];
    println!("{:?} {:?}", stdin().lock().read_until(b'c', &mut v), v);
    println!("{:?}", stdin().bytes().next());
    let mut x = [0; 4];
    println!("{:?} {:?}", stdin().read_exact(&mut x), x);
    println!("{:?}", stdin().lines().next());
    println!("{:?} {:?}", stdin().read_line(&mut s), s);
    println!("{:?}", stdin().lock().take(4).read_to_string(&mut s));
    let mut big = vec![0u8; 20000];
    let mut n = 0;
    while n < big.len() {
        n += stdin().read(&mut big[n..]).unwrap(); // as much as there is, which through a pipe may be less
    }
    println!("{:?}", &big[19990..]);
    println!("{:?}", stdin().lock().bytes().take(9000).filter(|b| *b.as_ref().unwrap() == b'\n').count());
    let mut rest = String::new();
    println!("{:?} {}", stdin().read_to_string(&mut rest), &rest[rest.len() - 20..]);
    println!("{:?} {:?} {:?}", stdin().read(&mut b), stdin().read(&mut big), stdin().read_to_end(&mut v));
    println!("{:?} {:?}", stdin().read_line(&mut s), stdin().lines().next().is_none());
}
