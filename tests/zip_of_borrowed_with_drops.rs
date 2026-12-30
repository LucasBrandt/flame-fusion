struct Loud;
impl Drop for Loud {
    fn drop(&mut self) {
        println!("x");
    }
}
fn over<I: Iterator<Item = i32>>(it: I) -> i32 {
    it.zip([1, 2]).map(|(a, b)| a * b).sum()
}
fn dynamic(it: &mut dyn Iterator<Item = i32>) -> i32 {
    it.zip([1, 2]).map(|(a, b)| a * b).sum()
}
struct W<'a, I>(&'a mut I);
fn main() {
    let _l = Loud;
    let v = [1, 2, 3, 4, 5, 6, 7, 8];
    let w = [5, 6];
    let mut a = v.iter();
    println!(
        "{:?} {:?}",
        (&mut a).zip(w.iter()).collect::<Vec<_>>(),
        a.next()
    );
    let mut a = v.iter();
    let r = &mut a;
    println!("{:?} {:?}", r.zip(w.iter()).collect::<Vec<_>>(), a.next());
    let mut a = v.iter();
    println!(
        "{:?} {:?}",
        w.iter().zip(&mut a).collect::<Vec<_>>(),
        a.next()
    );
    let mut a = v.iter();
    println!(
        "{:?} {:?}",
        a.by_ref().map(|x| x + 1).zip(w.iter()).collect::<Vec<_>>(),
        a.next()
    );
    let mut a = v.iter().copied();
    println!("{} {:?}", over(&mut a), a.next());
    println!("{} {:?}", over(a.by_ref()), a.next());
    println!("{} {:?}", dynamic(&mut a), a.next());
    let mut a = v.iter();
    let s = W(&mut a);
    println!("{:?} {:?}", s.0.zip(w.iter()).last(), a.next());
    let mut a = v.iter();
    for (x, y) in std::iter::zip(&mut a, &w) {
        print!("{x}{y} ");
    }
    println!("{:?}", a.next());
    let mut a = 0..9;
    for (x, y) in a.by_ref().zip(&w) {
        print!("{x}{y} ");
    }
    println!("{:?}", a.next());
    for (x, y) in (&mut a).zip(&w) {
        print!("{x}{y} ");
    }
    println!("{:?}", a);
    let mut a = v.chunks(2);
    println!(
        "{:?} {:?}",
        a.by_ref().enumerate().zip(&w).count(),
        a.next()
    );
    let mut b: Box<dyn Iterator<Item = i32>> = Box::new(v.into_iter());
    println!("{:?}", b.as_mut().zip(w).collect::<Vec<_>>());
    println!("{:?}", b.next());
    let mut z = v.iter().zip(w.iter());
    println!("{:?} {:?}", z.by_ref().zip(v.iter()).next(), z.next());
    let mut o = Some(v.iter());
    println!(
        "{:?} {:?}",
        o.as_mut().unwrap().zip(&w).count(),
        o.unwrap().next()
    );
    let mut a = v.iter();
    println!("{:?}", a.by_ref().zip(&w).next_back_or());
    println!("{:?}", a.next());
}
trait N: Iterator + Sized {
    fn next_back_or(mut self) -> Option<Self::Item> {
        self.next()
    }
}
impl<I: Iterator> N for I {}
