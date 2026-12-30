use std::rc::Rc; use std::sync::Arc;
#[derive(Eq,Debug)] struct A(i32); impl PartialEq for A { fn eq(&self, o:&A)->bool { println!("eq {} {}", self.0,o.0); self.0==o.0 } }
#[derive(Debug)] struct B(i32); impl PartialEq for B { fn eq(&self, o:&B)->bool { println!("eqB {} {}", self.0,o.0); self.0==o.0 } }
#[derive(PartialEq,Eq)] struct H { r: Rc<A> }
fn g<T: Eq>(a:&Rc<T>, b:&Rc<T>)->bool { a==b }
fn main(){ let a = Rc::new(A(1)); println!("{}", a==a.clone()); println!("{}", a!=a.clone()); println!("{}", a==Rc::new(A(1))); let b=Rc::new(B(1)); println!("{}", b==b.clone()); assert_eq!(a, a.clone()); println!("{}", g(&a,&a.clone())); println!("{}", H{r:a.clone()}==H{r:a.clone()}); let c=Arc::new(A(2)); println!("{}", c==c.clone()); println!("{}", vec![a.clone()]==vec![a.clone()]); println!("{}", Some(c.clone())==Some(c.clone())); println!("{}", vec![a.clone()].contains(&a)); }
