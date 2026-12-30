// Something that is Copy goes into an Rc or a Box as a trait object: a copy does, and the one that was there stays.
use std::rc::Rc;
trait W { fn w(&self) -> String; fn m(&mut self); }
impl W for (u8,) { fn w(&self) -> String { format!("t{}", self.0) } fn m(&mut self) { self.0 += 1 } }
impl W for [u8; 2] { fn w(&self) -> String { format!("a{}", self[0]) } fn m(&mut self) { self[0] += 1 } }
#[derive(Clone, Copy)] struct S(u8);
impl W for S { fn w(&self) -> String { format!("s{}", self.0) } fn m(&mut self) { self.0 += 1 } }
impl W for u8 { fn w(&self) -> String { format!("u{}", self) } fn m(&mut self) { *self += 1 } }
fn rd<'a, T: W + Copy + 'a>(x: T) -> String { let mut b: Rc<dyn W + 'a> = Rc::new(x); Rc::get_mut(&mut b).unwrap().m(); let mut c: Box<dyn W + 'a> = Box::new(x); c.m(); c.m(); b.w() + &c.w() + &x.w() }
fn main() {
    println!("{} {} {} {}", rd((1,)), rd([1, 2]), rd(S(1)), rd(1));
    let mut t = (1u8,); let mut s = S(1); let mut a = [1, 2];
    let mut v: Vec<Rc<dyn W>> = vec![Rc::new(t), Rc::new(s), Rc::new(a)];
    t.0 = 9; s.0 = 9; a[0] = 9;
    for x in &mut v { Rc::get_mut(x).unwrap().m(); }
    println!("{} {}{}{}", v.iter().map(|x| x.w()).collect::<String>(), t.w(), s.w(), a.w());
}
