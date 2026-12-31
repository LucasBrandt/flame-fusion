// `Pin::clone(&x)`, which is what is in the Pin that clones.
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
#[derive(Debug)]
struct V(i32);
impl Clone for V {
    fn clone(&self) -> V {
        print!("c{} ", self.0);
        V(self.0 + 100)
    }
}
fn main() {
    let a: Pin<Box<V>> = Box::pin(V(1));
    let b = Pin::clone(&a);
    println!("{b:?}");
    let c = Pin::<Box<V>>::clone(&a);
    println!("{c:?}");
    let d: Pin<Rc<V>> = Rc::pin(V(2));
    let e = Pin::clone(&d);
    println!("{e:?}");
    let v = V(3);
    let f: Pin<&V> = Pin::new(&v);
    let g = Pin::clone(&f);
    println!("{g:?}");
    let h = Clone::clone(&a);
    println!("{h:?}");
    let i = <Pin<Box<V>> as Clone>::clone(&a);
    println!("{i:?}");
    let mut j = Box::pin(V(5));
    Pin::clone_from(&mut j, &a);
    println!("{j:?}");
    let k = Box::<V>::clone(&Box::new(V(6)));
    println!("{k:?}");
    let l = Box::clone(&Box::new(V(7)));
    println!("{l:?}");
    let v = vec![Box::pin(V(8))];
    println!("{:?}", v.iter().map(Pin::clone).collect::<Vec<_>>());
    println!("{:?}", Some(&a).map(Pin::clone));
    let p: Pin<Arc<V>> = Arc::pin(V(9));
    println!("{:?}", Some(&p).map(Pin::clone));
}
