// A constant of a type with parameters may be impossible for some of them. That is no error where nobody comes to it.
struct Picked<const N: usize>;
impl<const N: usize> Picked<N> {
    const LAST: usize = N - 1;
    const SHARE: usize = 100 / N;
    const CHECKED: usize = checked(N);
    const FIRST: u8 = [7u8; N][0];
    const OF_OTHERS: usize = Self::LAST + Self::SHARE;
}
const fn checked(n: usize) -> usize {
    assert!(n > 0, "none at all");
    n
}
struct All<const N: usize>;
impl<const N: usize> All<N> {
    const SUM: fn() -> usize = if N > 0 {
        || Picked::<N>::LAST + Picked::<N>::SHARE + Picked::<N>::CHECKED + Picked::<N>::FIRST as usize + Picked::<N>::OF_OTHERS
    } else {
        || 0
    };
}

trait Shape {
    const CORNERS: usize;
    const ANGLES: usize = 180 * (Self::CORNERS - 2);
    fn angles() -> Option<usize> { if Self::CORNERS > 2 { Some(Self::late()) } else { None } }
    fn late() -> usize { const { Self::CORNERS }; Self::ANGLES }
}
struct Triangle;
struct Line;
impl Shape for Triangle { const CORNERS: usize = 3; }
impl Shape for Line {
    const CORNERS: usize = 2;
    fn late() -> usize { 0 }
}

struct Never<T>(T);
impl<T> Never<T> {
    const STOP: () = panic!("never");
    const TEXT: &'static str = match std::mem::size_of::<T>() { 0 => panic!("nothing in it"), 1 => "a byte", _ => "more" };
}
impl<T> Drop for Never<T> {
    fn drop(&mut self) { Self::STOP }
}
fn forget<T>(x: T) {
    if false {
        let n = Never(x);
        std::mem::forget(n);
    }
}

fn main() {
    println!("{} {} {}", All::<0>::SUM(), All::<1>::SUM(), All::<4>::SUM());
    println!("{:?} {:?}", Triangle::angles(), Line::angles());
    println!("{} {}", Never::<u8>::TEXT, Never::<u32>::TEXT);
    forget(5);
}
