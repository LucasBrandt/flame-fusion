// A bound says what a type parameter is: `impl Into<Vec<T>>` of a list, a text, a Cow; and conversions into cells.
use std::borrow::Cow;
use std::collections::*;
use std::fmt::Debug;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
fn first<T: Clone + Debug>(items: impl Into<Vec<T>>) -> T { let v = items.into(); v[0].clone() }
fn second<T: Clone + Debug, V: Into<Vec<T>>>(items: V) -> T { let v: Vec<T> = items.into(); v[1].clone() }
fn whole<T>(items: T) -> Vec<char> where T: Into<Vec<char>> { items.into() }
fn opt<T: Debug>(x: impl Into<Option<T>>) -> String { format!("{:?}", x.into()) }
fn shared<T: Debug + ?Sized>(x: impl Into<Rc<T>>) -> String { let r = x.into(); let s = Rc::clone(&r); format!("{:?} {}", s, Rc::strong_count(&r)) }
fn boxed<T: Debug>(x: impl Into<Box<[T]>>) -> String { let b = x.into(); format!("{:?} {}", b, b.len()) }
fn guarded<T: Debug>(x: impl Into<Mutex<T>>) -> String { format!("{:?}", x.into().into_inner().unwrap()) }
fn set<T: Ord + Debug>(x: impl Into<BTreeSet<T>>) -> String { format!("{:?}", x.into()) }
fn map<K: Ord + Debug, V: Debug>(x: impl Into<BTreeMap<K, V>>) -> String { format!("{:?}", x.into()) }
fn deque<T: Debug>(x: impl Into<VecDeque<T>>) -> String { let mut d = x.into(); d.rotate_left(1); format!("{:?}", d) }
fn heap<T: Ord + Debug>(x: impl Into<BinaryHeap<T>>) -> String { format!("{:?}", x.into().into_sorted_vec()) }
struct List<T>(Vec<T>);
impl<T: Debug> List<T> {
    fn new(v: impl Into<Vec<T>>) -> Self { List(v.into()) }
    fn show(&self) -> String { format!("{:?}", self.0) }
    fn push_all(&mut self, more: impl Into<Vec<T>>) -> &mut Self { self.0.extend(more.into()); self }
}
fn main() {
    println!("{:?}", first(vec!['a']));
    println!("{:?}", first("abc".chars().collect::<Vec<_>>()));
    println!("{:?}", second("abc".chars().collect::<Vec<_>>()));
    println!("{:?}", first([1u8, 2]));
    println!("{:?}", first([1, 2]));
    println!("{:?}", first([1.5, 2.5]) + 1.0f32);
    println!("{:?}", first("xyz"));
    println!("{:?}", first(String::from("xyz")));
    println!("{:?}", first(&["p", "q"][..]));
    println!("{:?}", first(&[Some(1), None]));
    println!("{:?}", first(VecDeque::from([3i64, 4])));
    println!("{:?}", first(BinaryHeap::from([3i64, 4])).pow(2));
    println!("{:?}", first(Box::<[&str]>::from(["b"])));
    println!("{:?}", first(Cow::Borrowed(&[7u16, 8][..])));
    println!("{:?}", first(vec![vec![1], vec![2]]));
    println!("{:?}", whole(vec!['q']));
    println!("{}", opt(5u8));
    println!("{}", opt("s"));
    println!("{}", shared::<[u8]>(vec![1, 2]));
    println!("{} {}", boxed(vec![1, 2]), boxed([Some('a')]));
    println!("{}", guarded(17));
    println!("{} {}", set([3, 1, 2]), set(BTreeSet::from(["x"])));
    println!("{}", map([("b", 1), ("a", 2)]));
    println!("{} {}", deque(vec![1, 2, 3]), deque(['a', 'b']));
    println!("{} {}", heap(vec![5, 1, 3]), heap([2.5f64.to_bits(), 1]));
    println!("{}", List::new([1u8, 2]).show());
    println!("{}", List::new("hey").push_all(vec![1]).push_all([2, 3]).show());
    println!("{}", List::new(["x", "y"]).push_all(&["z"][..]).show());
    let v = vec![1.5f32]; println!("{:?}", first(v.clone()));
    let arc: Arc<str> = "a".into(); println!("{arc}");
}
