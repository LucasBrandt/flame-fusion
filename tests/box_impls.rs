// More impls for smart pointers next to impls for what is in them.
use std::collections::{BTreeMap, HashMap};
use std::fmt::{Debug, Display};
use std::ops::{Add, Deref, Index};
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex};
trait Visit { type Out: Debug; fn visit(self) -> Self::Out; }
impl Visit for i32 { type Out = i32; fn visit(self) -> i32 { self * 2 } }
impl<T: Visit> Visit for Box<T> { type Out = (T::Out, &'static str); fn visit(self) -> Self::Out { ((*self).visit(), "box") } }
impl<T: Visit + Clone> Visit for Rc<T> { type Out = Vec<T::Out>; fn visit(self) -> Self::Out { vec![(*self).clone().visit(), T::clone(&self).visit()] } }
impl<T: Visit> Visit for Option<T> { type Out = Option<T::Out>; fn visit(self) -> Self::Out { self.map(|x| x.visit()) } }
impl<A: Visit, B: Visit> Visit for (A, B) { type Out = (A::Out, B::Out); fn visit(self) -> Self::Out { (self.0.visit(), self.1.visit()) } }
trait Handler { fn handle(&mut self, x: i32) -> i32; fn name(&self) -> String { "anon".into() } }
impl<F: FnMut(i32) -> i32> Handler for F { fn handle(&mut self, x: i32) -> i32 { self(x) } }
struct Chain(Vec<Box<dyn Handler>>);
impl Handler for Chain { fn handle(&mut self, x: i32) -> i32 { self.0.iter_mut().fold(x, |x, h| h.handle(x)) } fn name(&self) -> String { format!("chain{}", self.0.len()) } }
trait Node { fn eval(&self, env: &HashMap<String, f64>) -> f64; fn boxed(self) -> Box<dyn Node> where Self: Sized + 'static { Box::new(self) } }
struct Num(f64); struct Var(String); struct Sum(Box<dyn Node>, Box<dyn Node>);
impl Node for Num { fn eval(&self, _: &HashMap<String, f64>) -> f64 { self.0 } }
impl Node for Var { fn eval(&self, env: &HashMap<String, f64>) -> f64 { env[&self.0] } }
impl Node for Sum { fn eval(&self, env: &HashMap<String, f64>) -> f64 { self.0.eval(env) + self.1.eval(env) } }
impl Node for Box<dyn Node> { fn eval(&self, env: &HashMap<String, f64>) -> f64 { (**self).eval(env) + 0.5 } }
impl Add for Box<dyn Node> { type Output = Box<dyn Node>; fn add(self, o: Self) -> Self { Box::new(Sum(self, o)) } }
trait Describe { fn describe(&self) -> String; }
impl<T: Display + ?Sized> Describe for &T { fn describe(&self) -> String { format!("&{}", self) } }
impl Describe for String { fn describe(&self) -> String { format!("string {self}") } }
impl Describe for Box<str> { fn describe(&self) -> String { format!("boxed str {self}") } }
impl Describe for Arc<str> { fn describe(&self) -> String { format!("arc str {self}") } }
impl Describe for Rc<str> { fn describe(&self) -> String { format!("rc str {self}") } }
impl<T: Describe> Describe for [T] { fn describe(&self) -> String { self.iter().map(|x| x.describe()).collect::<Vec<_>>().join("; ") } }
impl<T: Describe> Describe for Box<[T]> { fn describe(&self) -> String { format!("box of {}", (**self).describe()) } }
impl<T: Describe> Describe for Arc<Mutex<T>> { fn describe(&self) -> String { format!("locked {}", self.lock().unwrap().describe()) } }
impl<T: Describe> Describe for Weak<T> { fn describe(&self) -> String { self.upgrade().map_or("gone".into(), |x| x.as_ref().describe()) } }
impl<T: Describe> Describe for std::sync::Weak<T> { fn describe(&self) -> String { "arc weak".into() } }
struct Tree { kids: Vec<Rc<Tree>>, value: i32 }
struct Shared(Arc<Vec<i32>>);
impl Deref for Shared { type Target = [i32]; fn deref(&self) -> &[i32] { &self.0 } }
impl Index<Box<usize>> for Shared { type Output = i32; fn index(&self, i: Box<usize>) -> &i32 { &self.0[*i] } }
impl From<Tree> for Box<dyn Node> { fn from(t: Tree) -> Self { Num(t.sum() as f64).boxed() } }
impl From<i32> for Shared { fn from(x: i32) -> Self { Shared(Arc::new(vec![x])) } }
impl From<Box<i32>> for Shared { fn from(x: Box<i32>) -> Self { Shared(Arc::new(vec![*x, *x])) } }
impl Tree { fn sum(self: &Self) -> i32 { self.value + self.kids.iter().map(|k| k.sum()).sum::<i32>() } fn wrap(self: Box<Self>) -> Rc<Tree> { Rc::new(Tree { value: 1, kids: vec![Rc::new(*self)] }) } fn share(self: Arc<Self>) -> usize { Arc::strong_count(&self) } }
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
struct Key(Box<i32>, Arc<str>, Option<Box<Key>>);
fn both<T: Visit + Copy>(x: T) -> (T::Out, <Box<T> as Visit>::Out) { (x.visit(), Box::new(x).visit()) }
fn run(mut h: impl Handler, x: i32) -> String { format!("{}={}", h.name(), h.handle(x)) }
fn main() {
    println!("{:?} {:?} {:?}", 4.visit(), Box::new(4).visit(), Rc::new(Box::new(4)).visit());
    println!("{:?} {:?}", Some(Box::new(1)).visit(), (Box::new(Some(2)), Rc::new(3)).visit());
    println!("{:?}", both(21));
    let items: Vec<Box<i32>> = vec![Box::new(1), Box::new(2)];
    println!("{:?}", items.into_iter().map(Visit::visit).collect::<Vec<_>>());
    println!("{:?}", [Box::new(5)].map(<Box<i32> as Visit>::visit));
    let mut total = 0;
    println!("{} {}", run(|x| { total += x; total }, 3), run(Chain(vec![Box::new(|x| x + 1), Box::new(Chain(vec![])), Box::new(|x| x * 10)]), 4));
    let env = HashMap::from([("x".to_string(), 2.0)]);
    let e = Var("x".into()).boxed() + Num(1.0).boxed();
    println!("{} {} {}", e.eval(&env), (*e).eval(&env), (&e).eval(&env));
    let t = Tree { value: 3, kids: vec![Rc::new(Tree { value: 4, kids: vec![] })] };
    let w = Box::new(t).wrap();
    println!("{} {}", w.sum(), Arc::new(Tree { value: 0, kids: vec![w.clone()] }).share());
    let n: Box<dyn Node> = Tree { value: 9, kids: vec![w] }.into();
    println!("{}", n.eval(&env));
    let (b, a, r): (Box<str>, Arc<str>, Rc<str>) = ("b".into(), "a".into(), "r".into());
    println!("{} | {} | {} | {} | {}", b.describe(), a.describe(), r.describe(), "s".describe(), String::from("o").describe());
    println!("{}", vec![b.clone(), "c".into()].into_boxed_slice().describe());
    println!("{}", [a.clone(), Arc::from("d")][..].describe());
    println!("{}", Arc::new(Mutex::new(a.clone())).describe());
    let (rs, aw) = (Rc::new(String::from("up")), Arc::new(String::from("up")));
    println!("{} {} {}", Rc::downgrade(&rs).describe(), Weak::<String>::new().describe(), Arc::downgrade(&aw).describe());
    let s = Shared(Arc::new(vec![5, 6, 7]));
    println!("{} {} {} {}", s[Box::new(1)], s.len(), Shared::from(8).len(), Shared::from(Box::new(8)).len());
    let k = Key(Box::new(1), "k".into(), Some(Box::default()));
    let mut m = BTreeMap::new();
    m.insert(k.clone(), Box::new([1, 2]));
    println!("{:?} {} {:?}", m, k == k.clone(), k.2.as_ref().unwrap() < &Box::new(k.clone()));
}
