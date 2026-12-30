use std::collections::*;
use std::rc::Rc;
use std::sync::*;
#[derive(Debug)]
enum E {
    A(i32),
    B { s: String },
}
#[derive(Debug)]
struct G<T>(T);
union U {
    a: i32,
    b: f32,
}
fn eat<T>(_: T) {}
fn main() {
    unsafe {
        let mut x = E::A(1);
        let p = &raw const x;
        eat(x);
        x = E::B { s: "q".into() };
        println!("1 {:?} {}", *p, p == &raw const x);
        let y = x;
        x = E::A(3);
        println!("{:?} {:?} {:?}", *p, x, y);
        let mut x = G(E::A(1));
        let p = &raw const x;
        let y = x;
        x = G(E::A(4));
        println!("2 {:?} {:?} {:?}", *p, x, y);
        let mut x = Rc::new(4);
        let p = &raw const x;
        let y = x;
        x = Rc::new(5);
        println!("3 {:?} {:?} {:?}", *p, x, y);
        let mut x = Box::new(4);
        let p = &raw const x;
        let y = x;
        x = Box::new(5);
        println!("4 {:?} {:?} {:?}", *p, x, y);
        let mut x = Mutex::new(4);
        let p = &raw const x;
        let y = x;
        x = Mutex::new(5);
        println!("5 {:?} {:?} {:?}", *p, x, y);
        let mut x = vec![1, 2].into_iter();
        let p = &raw const x;
        let y = x;
        x = vec![3].into_iter();
        println!("6 {:?} {:?} {:?}", *p, x, y);
        let mut x = 0..3;
        let p = &raw const x;
        let y = x;
        x = 1..4;
        println!("7 {:?} {:?} {:?}", *p, x, y);
        let mut x = "abc".chars();
        let p = &raw const x;
        let y = x;
        x = "d".chars();
        println!("8 {:?} {:?} {:?}", *p, x, y);
        let mut x = U { a: 1 };
        let p = &raw const x;
        let y = x;
        x = U { a: 2 };
        println!("9 {:?} {:?} {:?}", (*p).a, x.a, y.a);
        let mut x: Option<String> = Some("a".into());
        let p = &raw const x;
        let y = x;
        x = Some("b".into());
        println!("10 {:?} {:?} {:?}", *p, x, y);
        let mut x = Ok::<_, String>(vec![1]);
        let p = &raw const x;
        let y = x;
        x = Ok(vec![2]);
        println!("11 {:?} {:?} {:?}", *p, x, y);
        let mut x: Box<dyn Fn() -> i32> = Box::new(|| 1);
        let p = &raw const x;
        let y = x;
        x = Box::new(|| 2);
        println!("12 {:?} {:?} {:?}", (*p)(), x(), y());
        let mut x = std::cell::OnceCell::from(1);
        let p = &raw const x;
        let y = x;
        x = 2.into();
        println!("13 {:?} {:?} {:?}", *p, x, y);
        let mut x = BinaryHeap::from([1]);
        let p = &raw const x;
        let y = x;
        x = [2].into();
        println!("14 {:?} {:?} {:?}", *p, x, y);
        let mut x = LinkedList::from([1]);
        let p = &raw const x;
        let y = x;
        x = [2].into();
        println!("15 {:?} {:?} {:?}", *p, x, y);
        let mut x = std::path::PathBuf::from("a");
        let p = &raw const x;
        let y = x;
        x = "b".into();
        println!("16 {:?} {:?} {:?}", *p, x, y);
        let mut x = std::iter::repeat(1).take(3);
        let p = &raw const x;
        let y = x;
        x = std::iter::repeat(2).take(3);
        println!(
            "17 {:?} {:?} {:?}",
            (*p).clone().sum::<i32>(),
            x.sum::<i32>(),
            y.sum::<i32>()
        );
    }
}
