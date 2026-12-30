struct D(i32);
impl Drop for D {
    fn drop(&mut self) {
        print!(" -{}", self.0);
    }
}
struct Up(i32);
impl Iterator for Up {
    type Item = i32;
    fn next(&mut self) -> Option<i32> {
        self.0 += 1;
        print!(" n{}", self.0);
        if self.0 > 6 { None } else { Some(self.0) }
    }
}
fn evens<'a>(v: &'a [i32]) -> Box<dyn Iterator<Item = i32> + 'a> {
    Box::new(v.iter().copied().filter(|x| x % 2 == 0))
}
fn chain(n: i32) -> Box<dyn Iterator<Item = i32>> {
    if n == 0 {
        Box::new(std::iter::empty())
    } else {
        Box::new(std::iter::once(n).chain(chain(n - 1)))
    }
}
fn main() {
    let v = [1, 2, 3, 4, 5, 6];
    let mut b: Box<dyn Iterator<Item = D>> = Box::new((0..5).map(D));
    println!("{:?}", b.next().map(|d| d.0));
    println!("{:?}", b.nth(1).map(|d| d.0));
    drop(b);
    println!();
    let mut b: Box<dyn Iterator<Item = D>> = Box::new(vec![D(1), D(2), D(3), D(4)].into_iter());
    b.next();
    let c = b.collect::<Vec<_>>();
    println!("{} {}", c.len(), c.capacity());
    drop(c);
    println!();
    let b: Box<dyn Iterator<Item = i32>> = Box::new(vec![1, 2, 3, 4, 5].into_iter().skip(3));
    let c = b.collect::<Vec<_>>();
    println!("{} {}", c.len(), c.capacity());
    println!(
        "{:?} {:?}",
        evens(&v).zip(&v).collect::<Vec<_>>(),
        chain(4).size_hint()
    );
    let mut u = Up(0);
    println!("{:?}", u.by_ref().zip(&v[..2]).collect::<Vec<_>>());
    println!("{:?}", u.next());
    let mut b: Box<dyn Iterator<Item = i32>> = Box::new(Up(1));
    println!("{:?}", v[..2].iter().zip(&mut b).last());
    println!("{:?}", b.next());
    let mut b: Box<dyn DoubleEndedIterator<Item = i32>> = Box::new(v.into_iter());
    println!("{:?} {:?}", b.next_back(), b.rev().zip(1..).last());
    let mut b: Box<dyn ExactSizeIterator<Item = i32>> = Box::new(v.into_iter());
    println!(
        "{} {:?} {:?}",
        b.len(),
        b.next(),
        b.by_ref().zip([1, 2]).count()
    );
    println!("{:?}", b.len());
    let mut all: Vec<Box<dyn Iterator<Item = i32>>> =
        vec![Box::new(0..3), Box::new([7, 8].into_iter())];
    for i in all.iter_mut() {
        for (a, b) in i.zip(5..6) {
            print!("{a} {b} ");
        }
    }
    println!("{:?}", all.into_iter().flatten().collect::<Vec<_>>());
    let i: &mut dyn Iterator<Item = i32> = &mut (0..4);
    println!("{:?} {:?}", i.take(1).zip(0..).count(), i.next());
    let p: &dyn std::any::Any = &3;
    println!("{}", p.is::<i32>());
}
