// What `bytes()` says about how many are left.
use std::io::{self, BufRead, BufReader, Cursor, Read};

struct Mine(u8);

impl Read for Mine {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.0 == 0 || buf.is_empty() {
            return Ok(0);
        }
        self.0 -= 1;
        buf[0] = self.0;
        Ok(1)
    }
}

fn main() {
    let data: &[u8] = &[1, 2, 3, 4, 5];
    println!("{:?} {:?}", data.bytes().size_hint(), io::empty().bytes().size_hint());
    println!("{:?} {:?}", io::repeat(1).bytes().size_hint(), Mine(3).bytes().size_hint());
    println!("{:?} {:?}", data.chain(data).bytes().size_hint(), data.chain(Mine(3)).bytes().size_hint());
    println!("{:?} {:?}", data.take(3).bytes().size_hint(), Mine(9).take(4).bytes().size_hint());
    println!("{:?} {:?}", io::repeat(1).take(4).bytes().size_hint(), Cursor::new(vec![1, 2]).bytes().size_hint());
    let mut r = BufReader::with_capacity(4, data);
    r.fill_buf().unwrap();
    println!("{:?}", r.bytes().size_hint());
    let mut b = data.bytes();
    b.next();
    println!("{:?} {:?}", b.size_hint(), b.collect::<io::Result<Vec<u8>>>().unwrap());
    let mut m = Mine(3);
    println!("{:?} {:?}", m.by_ref().bytes().size_hint(), m.bytes().map(|b| b.unwrap()).collect::<Vec<_>>());
    let boxed: Box<dyn Read> = Box::new(Mine(2));
    println!("{:?}", boxed.bytes().size_hint());
}
