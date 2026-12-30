// Impls for a Box of a list: found through an Rc, with items that only the impl knows, and next to one for slices.
mod lists {
    use std::rc::Rc;
    trait W {
        fn w(&self) -> String;
        fn d(&self) -> String {
            format!("d {}", self.w())
        }
    }
    impl W for bool {
        fn w(&self) -> String {
            "b".into()
        }
    }
    impl<T: W> W for [T] {
        fn w(&self) -> String {
            "[]".into()
        }
    }
    impl W for Box<Vec<char>> {
        fn w(&self) -> String {
            format!("box vec {}", self.len())
        }
    }
    pub fn main() {
        let x: Rc<dyn W> = Rc::new(Box::new(vec![]));
        println!("{} {}", x.w(), (&&x).d());
    }
}
use std::rc::Rc;
trait W {
    fn w(&self) -> String;
    fn d(&self) -> String {
        format!("d {}", self.w())
    }
}
impl W for Box<Vec<char>> {
    fn w(&self) -> String {
        format!("box vec {}", self.len())
    }
}
impl W for Box<i32> {
    fn w(&self) -> String {
        format!("box {}", **self)
    }
}
impl<T: W> W for Rc<T> {
    fn w(&self) -> String {
        format!("rc {}", (**self).w())
    }
}
fn g<T: W>(x: &T) -> String {
    x.w()
}
fn main() {
    lists::main();
    let x = Rc::new(Box::new(vec!['a']));
    println!("{} {}", x.w(), x.d());
    println!("{}", (*x).w());
    println!("{}", g(&x));
    println!("{}", g(&*x));
    let y: &dyn W = &x;
    println!("{}", y.w());
    let z: &dyn W = &*x;
    println!("{}", z.w());
    let r: Rc<dyn W> = x.clone();
    println!("{}", r.w());
    let x = Rc::new(Box::new(5));
    println!("{} {}", x.w(), x.d());
    println!("{}", (*x).w());
    more();
}
fn more() {
    let x: Rc<dyn W> = Rc::new(Box::new(vec![]));
    println!("{} {}", x.w(), (&&x).d());
    let x: Box<dyn W> = Box::new(Box::new(vec![]));
    println!("{}", x.w());
    let x: Rc<dyn W> = Rc::new(Box::new(Vec::new()));
    println!("{}", x.w());
}
