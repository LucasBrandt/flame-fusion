// A method of the program's called drop; a From for Arc next to std's own.
use std::sync::Arc; use std::rc::Rc;
trait Gen { type Out; fn generate(&mut self, o: &mut Self::Out); fn drop(&mut self, _r: &mut Self::Out) {} }
struct Core { s: [u32; 4] } impl Gen for Core { type Out = [u32; 2]; fn generate(&mut self, o: &mut [u32; 2]) { o[0] = self.s[0]; self.s[0] += 1; } }
struct Loud(u8); impl Gen for Loud { type Out = u8; fn generate(&mut self, o: &mut u8) { *o = self.0; } fn drop(&mut self, r: &mut u8) { println!("loud {} {}", self.0, r); } }
struct Block<G: Gen> { results: G::Out, core: G }
impl<G: Gen> Drop for Block<G> { fn drop(&mut self) { self.core.drop(&mut self.results); } }
impl<G: Gen> Block<G> where G::Out: Default { fn new(core: G) -> Self { Block { core, results: Default::default() } } fn go(&mut self) { self.core.generate(&mut self.results); } }
struct Rng { core: Block<Core> } impl Rng { fn seed(s: [u32; 4]) -> Rng { let core = Core { s }; Rng { core: Block::new(core) } } fn get(&self) -> [u32; 4] { self.core.core.s } }
impl Clone for Rng { fn clone(&self) -> Rng { Rng::seed(self.get()) } }
enum Imp { A(Rng), B(u8) } impl Clone for Imp { fn clone(&self) -> Imp { match *self { Imp::A(ref r) => Imp::A(r.clone()), Imp::B(b) => Imp::B(b) } } }
#[derive(Clone)] struct Test { rng: Imp } struct Smol(Repr); enum Repr { Heap(Arc<str>), In(u8) }
impl From<Smol> for Arc<str> { fn from(s: Smol) -> Self { match s.0 { Repr::Heap(d) => d, Repr::In(n) => n.to_string().into() } } }
impl From<Arc<str>> for Smol { fn from(s: Arc<str>) -> Self { Smol(Repr::Heap(s)) } } impl From<Smol> for String { fn from(s: Smol) -> Self { let a: Arc<str> = s.into(); a.to_string() } }
fn main() {
    let mut t = Test { rng: Imp::A(Rng::seed([1, 2, 3, 4])) }; if let Imp::A(r) = &mut t.rng { r.core.go(); println!("{:?}", r.core.results); } let u = t.clone(); drop(t); if let Imp::A(r) = &u.rng { println!("{:?}", r.get()); } let v = Test { rng: Imp::B(1) }.clone(); println!("{}", matches!(v.rng, Imp::B(1)));
    let mut l = Block::new(Loud(3)); l.go(); { let _m = Block::new(Loud(4)); } drop(l);
    let a: Arc<str> = Arc::from("x"); let b: Arc<str> = "y".into(); let s = String::from("z"); let c: Arc<str> = Arc::from(s.as_str()); let d: Arc<str> = s.into(); let e = Arc::<str>::from(Smol(Repr::In(5))); let f: Rc<str> = Rc::from("r"); println!("{a} {b} {c} {d} {e} {f} {}", String::from(Smol::from(a.clone())));
    let g: Arc<[u8]> = Arc::from(vec![1u8]); let h = Smol(Repr::Heap(Arc::from("q".to_string()))); let i: Arc<str> = h.into(); println!("{:?} {}", g, i);
}
