// Readers over a long text, a little at a time. None of this may look at all of it again each time.
use std::io::{BufRead, BufReader, Cursor, Read};

fn main() {
    let mut text = String::new();
    for i in 0..30000 {
        text.push_str(&format!("line {} of it all\n", i));
    }
    let bytes = text.clone().into_bytes();
    println!("{}", Cursor::new(bytes.clone()).lines().map(|l| l.unwrap().len()).sum::<usize>());
    println!("{}", (&bytes[..]).lines().map(|l| l.unwrap().len()).sum::<usize>());
    println!("{}", BufReader::new(&bytes[..]).lines().map(|l| l.unwrap().len()).sum::<usize>());
    println!("{}", BufReader::new(&bytes[..]).split(b' ').count());
    println!("{}", (&bytes[..]).bytes().take(50000).filter(|b| *b.as_ref().unwrap() == b'0').count());
    let mut r = Cursor::new(bytes.clone());
    let mut four = [0; 4];
    let mut sum = 0;
    while r.read_exact(&mut four).is_ok() {
        sum += four[1] as u32;
    }
    println!("{}", sum);
    // What is borrowed in a result is not walked through when the result goes.
    let part = |k: usize| -> Result<&[u8], String> { if k > bytes.len() { Err("too far".to_string()) } else { Ok(&bytes[k..]) } };
    println!("{}", (0..3000).map(|k| part(k).map(|p| p.len()).unwrap_or(0)).sum::<usize>());
}
