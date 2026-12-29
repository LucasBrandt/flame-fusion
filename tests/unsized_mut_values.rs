trait Up { fn up(&mut self); fn show(&self) -> String; }
impl Up for i32 { fn up(&mut self) { *self += 1 } fn show(&self) -> String { format!("i{}", self) } }
impl<T: Up + ?Sized> Up for &mut T { fn up(&mut self) { print!("via "); (**self).up() } fn show(&self) -> String { format!("&{}", (**self).show()) } }
fn go(x: &mut dyn Up) { x.up(); println!("{}", (*x).show()); }
fn same<T>(x: &mut T) -> &mut T { x }
struct P { n: i32 }
fn main() {
    let mut p = P { n: 1 };
    let mut n = 5;
    go(&mut n);
    go(&mut p.n);
    go(&mut 7);
    { let mut r = &mut n; go(&mut r); go(r); go(&mut same(&mut n)); }
    { let mut b: Box<dyn Up> = Box::new(&mut n); go(&mut b); b.up(); println!("{}", (*b).show()); go(&mut *b); }
    { let mut b: Box<dyn Up> = Box::new(same(&mut p.n)); go(&mut b); b.up(); println!("{}", (*b).show()); go(b.as_mut()); }
    { let r = &mut n; let mut b: Vec<Box<dyn Up + '_>> = vec![Box::new(r), Box::new(&mut p.n), Box::new(3)]; for b in &mut b { b.up(); println!("{}", (**b).show()); } }
    println!("{} {}", n, p.n);
}
impl<T: Up + ?Sized> Up for Box<T> { fn up(&mut self) { print!("box "); (**self).up() } fn show(&self) -> String { format!("b{}", (**self).show()) } }
