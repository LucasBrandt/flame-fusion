// Every mention of a constant is a value of its own, made without a clone(), and dropped.
#[derive(Debug, PartialEq, Clone)] struct Id(u8); impl Drop for Id { fn drop(&mut self) { println!("id {}", self.0); } }
#[derive(Debug, PartialEq, Clone)] struct Req { list: Vec<Id> } impl Req { pub const STAR: Req = Req { list: Vec::new() }; const ONE: Option<Id> = Some(Id(1)); fn len(&self) -> usize { self.list.len() } fn eat(self) -> usize { self.list.len() } }
fn show(r: &Req) -> usize { r.list.len() }
fn main() { copies();
    for _ in 0..2 {
        assert_eq!(Req { list: vec![] }, Req::STAR); let r = Req { list: vec![] }; assert_eq!(&r, &Req::STAR); assert_ne!(Some(&Req { list: vec![Id(2)] }), Some(&Req::STAR));
        println!("{} {} {}", show(&Req::STAR), Req::STAR.len(), Req::STAR.eat());
        println!("{:?} {:?}", Req::STAR, &Req::STAR); println!("{:?}", Req::ONE); println!("{:?}", Req::ONE.is_some());
        if let Some(x) = &Req::ONE { println!("{:?}", x); } match Req::STAR { ref s => println!("{}", s.len()) }
        let v = vec![Req::STAR, Req::STAR]; println!("{}", v.len()); let b = Req::STAR == Req::STAR; println!("{b}"); let Req { list } = Req::STAR; println!("{}", list.len());
    }
}
#[derive(Debug)] struct L(Vec<u8>, u8); impl Clone for L { fn clone(&self) -> L { println!("clone"); L(vec![], 9) } }
const C: L = L(Vec::new(), 1);
fn copies() { let mut a = C; a.0.push(1); let b = C; println!("{:?} {:?} {:?}", a, b, C.clone()); }
