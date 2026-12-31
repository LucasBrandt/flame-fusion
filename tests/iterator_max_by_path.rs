#[derive(Clone)]
struct P(u8);
impl Iterator for P {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        if self.0 == 0 {
            None
        } else {
            self.0 -= 1;
            Some(self.0 * 3 % 5)
        }
    }
}
#[derive(Clone)]
struct Q(u8);
impl Q {
    fn max(self) -> &'static str {
        "own"
    }
}
impl Iterator for Q {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        None
    }
    fn min(self) -> Option<u8> {
        Some(77)
    }
}
fn t<I: Iterator<Item = u8>>(i: I) -> Option<u8> {
    <I as Iterator>::max(i)
}
fn u<I: Iterator<Item = u8>>(i: I) -> Option<u8> {
    <I as Iterator>::min(i)
}
fn main() {
    println!("{:?} {:?} {:?} {:?} {:?}", t(P(4)), u(P(4)), t(Q(1)), u(Q(1)), t(vec![3u8, 9, 1].into_iter()));
    println!("{:?} {:?} {:?}", <Q as Iterator>::max(Q(1)), <Q as Iterator>::min(Q(1)), Q::max(Q(1)));
    let mut p = P(4);
    println!("{:?} {}", <&mut P as Iterator>::max(&mut p), p.0);
    println!("{:?}", <Box<dyn Iterator<Item = u8>> as Iterator>::min(Box::new(P(3))));
}
