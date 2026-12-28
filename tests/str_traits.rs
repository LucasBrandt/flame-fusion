trait Up { fn up(&self) -> String; fn len2(&self) -> usize; }
impl Up for str { fn up(&self) -> String { self.to_uppercase() } fn len2(&self) -> usize { self.len() } }
trait First<T> { fn first_or(&self, t: T) -> T; }
impl<T: Clone> First<T> for [T] { fn first_or(&self, t: T) -> T { self.get(0).cloned().unwrap_or(t) } }
fn main() { let mut s = String::from("ab"); s.push('c'); println!("{} {} {}", s.up(), "x".up(), s.len2()); let v = vec![1, 2]; println!("{} {} {}", v.first_or(9), [0u8; 0].first_or(7), v[1..].first_or(3)); let b: Box<str> = "q".into(); println!("{}", b.up()); let r = std::rc::Rc::new(String::from("rc")); println!("{}", r.up()); }
