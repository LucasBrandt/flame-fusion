// A map whose keys are Boxes of numbers, asked with a number: that number is no Box itself, whether it is a literal or has an
// impl of its own, and also where a Box of a number is an object because somebody wants its address.
use std::collections::*;
use std::rc::Rc;

trait N { fn n(&self) -> String; }
impl N for i32 { fn n(&self) -> String { "i32".to_string() } }
impl<T: N> N for Box<T> { fn n(&self) -> String { format!("box {}", (**self).n()) } }
impl<T: N> N for Rc<T> { fn n(&self) -> String { format!("rc {}", (**self).n()) } }

fn asked() {
    let mut m: HashMap<Box<i32>, i32> = HashMap::new();
    m.insert(Box::new(1), 5);
    let k = 1;
    println!("{:?} {}", m.get(&k), k.n());
    let mut m: HashMap<Rc<i32>, i32> = HashMap::new();
    m.insert(Rc::new(1), 5);
    let k = 1;
    println!("{:?} {}", m.get(&k), k.n());
}

fn main() {
    let first = Box::new(5);
    let place: *const i32 = &*first;
    let moved = first;
    println!("{}", place == &*moved as *const i32);
    asked();
    let mut m: HashMap<Box<i32>, i32> = HashMap::new();
    m.insert(Box::new(1), 5);
    println!("{:?}", m.get(&1));
    println!("{:?}", m.get_mut(&1));
    println!("{:?}", m.contains_key(&1));
    println!("{:?}", m[&1]);
    println!("{:?}", m.get_key_value(&1));
    println!("{:?}", m.remove(&1));
    let mut m: BTreeMap<Box<i32>, i32> = BTreeMap::new();
    m.insert(Box::new(1), 5);
    println!("{:?}", m.get(&1));
    println!("{:?}", m.get_mut(&1));
    println!("{:?}", m.contains_key(&1));
    println!("{:?}", m[&1]);
    println!("{:?}", m.range(0..).next());
    println!("{:?}", m.remove_entry(&1));
    let mut m: HashSet<Box<i32>> = HashSet::new();
    m.insert(Box::new(1));
    println!("{:?}", m.get(&1));
    println!("{:?}", m.contains(&1));
    println!("{:?}", m.take(&1));
    let mut m: BTreeSet<Box<i32>> = BTreeSet::new();
    m.insert(Box::new(1));
    println!("{:?}", m.get(&1));
    println!("{:?}", m.contains(&1));
    println!("{:?}", m.remove(&1));
}
