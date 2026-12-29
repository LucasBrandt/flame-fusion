// Two functions whose versions would like to have the same name, and a trait that only a bound mentions.
mod d {
    use std::io;
    pub struct D<R: io::Read> {
        pub inner: R,
    }
    impl<R: io::Read> D<R> {
        pub fn go(&mut self) -> io::Result<usize> {
            let mut b = [0u8; 2];
            let n = self.inner.read(&mut b)?;
            Ok(n + b[0] as usize)
        }
    }
}

struct E;

impl E {
    fn decode<T: std::fmt::Debug>(&self, t: T) -> String {
        format!("decode {t:?}")
    }
    fn decode_vec<T: std::fmt::Debug>(&self, t: T) -> String {
        format!("decode_vec {t:?}")
    }
}

fn main() {
    let mut c = std::io::Cursor::new(vec![1u8, 2, 3]);
    let mut d = d::D { inner: &mut c };
    println!("{:?} {:?}", d.go().unwrap(), d.go().unwrap());
    println!("{} {} {} {}", E.decode(vec![1u8]), E.decode(1.5f32), E.decode_vec(2u8), E.decode_vec(vec!["x"]));
}
