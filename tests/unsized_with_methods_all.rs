use std::mem::ManuallyDrop;
use std::ops::Deref;
use std::rc::Rc;
struct No<T: ?Sized>(ManuallyDrop<T>);
impl<T: ?Sized> Deref for No<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
struct Tag<T: ?Sized> {
    n: i32,
    x: T,
}
impl<T: ?Sized> Tag<T> {
    fn size(&self) -> usize {
        std::mem::size_of_val(&self.x)
    }
    fn up(&mut self) -> i32 {
        self.n += 1;
        self.n
    }
}
impl<T: ?Sized> Drop for Tag<T> {
    fn drop(&mut self) {
        println!("drop {} {}", self.n, std::mem::size_of_val(&self.x));
    }
}
trait Len {
    fn n(&self) -> usize;
}
struct P(usize);
impl Len for P {
    fn n(&self) -> usize {
        self.0
    }
}
fn main() {
    let p = No(ManuallyDrop::new(P(4)));
    let a: Box<No<dyn Len>> = Box::new(p);
    println!("{}", a.n());
    let t = Tag { n: 1, x: P(5) };
    {
        let r: &Tag<dyn Len> = &t;
        println!("{} {}", r.x.n(), r.size());
    }
    let mut b: Box<Tag<dyn Len>> = Box::new(t);
    println!("{} {} {}", b.up(), b.size(), b.x.n());
    let t = Rc::new(Tag {
        n: 7,
        x: [1u16, 2, 3],
    });
    let u: Rc<Tag<[u16]>> = t.clone();
    println!(
        "{} {} {}",
        u.size(),
        u.x.len(),
        Rc::ptr_eq(&u, &(t.clone() as Rc<Tag<[u16]>>))
    );
    drop(t);
    println!("{}", Rc::strong_count(&u));
    more();
}
fn more() {
    let t = Rc::new(Tag { n: 1, x: P(2) });
    let u: Rc<Tag<dyn Len>> = t.clone();
    println!("{} {} {}", u.size(), u.x.n(), t.x.0);
    drop(u);
    println!("{} {}", t.size(), Rc::strong_count(&t));
    let mut t = Tag { n: 5, x: P(9) };
    {
        let m: &mut Tag<dyn Len> = &mut t;
        m.up();
        m.n += 1;
        println!("{} {}", m.size(), m.x.n());
    }
    println!("{} {}", t.n, t.x.0);
    let mut t = Tag { n: 5, x: [1u8, 2] };
    {
        let m: &mut Tag<[u8]> = &mut t;
        m.up();
        m.x[1] = 7;
        println!("{} {:?}", m.size(), &m.x);
    }
    println!("{} {:?} {}", t.n, t.x, t.size());
    static S: Tag2<[i32; 2]> = Tag2 { x: [1, 2] };
    let r: &'static Tag2<[i32]> = &S;
    println!("{}", r.len());
    let v: Vec<Box<Tag2<[i32]>>> = vec![Box::new(Tag2 { x: [1] }), Box::new(Tag2 { x: [1, 2, 3] })];
    println!("{}", v.iter().map(|t| t.len()).sum::<usize>());
}
struct Tag2<T: ?Sized> {
    x: T,
}
impl Tag2<[i32]> {
    fn len(&self) -> usize {
        self.x.len()
    }
}
