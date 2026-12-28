trait Core { fn next(&mut self) -> u32; }
trait Rng: Core { fn gen<T: Pick>(&mut self) -> T { T::pick(self) } fn depth(&self) -> u32 { 0 } }
impl<R: Core + ?Sized> Rng for R {}
impl<R: Core + ?Sized> Core for &mut R { fn next(&mut self) -> u32 { (**self).next() + 100 } }
trait Pick { fn pick<R: Rng + ?Sized>(r: &mut R) -> Self; }
impl Pick for u32 { fn pick<R: Rng + ?Sized>(r: &mut R) -> u32 { r.next() } }
impl Pick for u64 { fn pick<R: Rng + ?Sized>(r: &mut R) -> u64 { let a: u32 = r.gen(); let b = r.gen::<u32>(); a as u64 * 1000 + b as u64 } }
struct Seq(u32);
impl Core for Seq { fn next(&mut self) -> u32 { self.0 += 1; self.0 } }
trait Who { fn who(&self) -> String; fn own(self) -> String where Self: Sized { format!("own {}", self.who()) } }
impl Who for Seq { fn who(&self) -> String { "seq".into() } }
impl<'a, T: Who> Who for &'a T { fn who(&self) -> String { format!("&{}", (**self).who()) } }
fn both<T: Who>(t: &T) -> String { format!("{} {}", t.who(), t.own()) }
fn main() {
    let mut s = Seq(0);
    let x: u64 = s.gen();
    println!("{} {}", x, s.next());
    let r = &mut s;
    println!("{} {}", r.next(), r.gen::<u64>());
    let y: u32 = (&mut *r).gen();
    println!("{}", y);
    let s = Seq(1);
    println!("{} | {} | {} | {}", both(&s), (&s).who(), (&&s).who(), (&s).own());
}
