// A Result is a list of one or none, wherever something is gone through.
fn sum<I: IntoIterator<Item = i32>>(items: I) -> i32 { items.into_iter().sum() }
fn looped<I: IntoIterator<Item = i32>>(items: I) -> i32 { let mut n = 0; for i in items { n += i; } n }
fn text<'a, I>(items: I) -> String where I: IntoIterator<Item = &'a String> { let mut s = String::new(); for i in items { s += i; } s }
fn change<'a, I: IntoIterator<Item = &'a mut i32>>(items: I) { for i in items { *i += 1; } }
fn first<I: IntoIterator>(items: I) -> Option<I::Item> { for i in items { return Some(i); } None }
use std::iter::Extend;
struct Bag(Vec<i32>);
impl Extend<i32> for Bag { fn extend<I: IntoIterator<Item = i32>>(&mut self, items: I) { for i in items { self.0.push(i); } } }
impl Extend<Bag> for Bag { fn extend<I: IntoIterator<Item = Bag>>(&mut self, bags: I) { for b in bags { self.0.extend(b.0); } } }
impl std::str::FromStr for Bag { type Err = String; fn from_str(s: &str) -> Result<Bag, String> { s.split(' ').map(|x| x.parse::<i32>().map_err(|e| e.to_string())).collect::<Result<_, _>>().map(Bag) } }
trait Pour { fn pour<I: IntoIterator<Item = i32>>(&mut self, items: I) -> usize; }
impl Pour for Bag { fn pour<I: IntoIterator<Item = i32>>(&mut self, items: I) -> usize { let mut n = 0; for i in items { self.0.push(i); n += 1; } n } }
fn all<I: IntoIterator<Item = i32>>(items: I) -> i32 { let mut n = 0; for i in items { n += i; } n }

struct Loud(i32);
impl Drop for Loud { fn drop(&mut self) { println!("drop {}", self.0); } }

fn main() {
    for l in Ok::<Loud, Loud>(Loud(1)) { println!("in {}", l.0); }
    for l in Err::<Loud, Loud>(Loud(2)) { println!("in {}", l.0); }
    for _ in Ok::<Loud, Loud>(Loud(3)) { break; }
    for l in &Ok::<Loud, ()>(Loud(4)) { println!("in {}", l.0); }
    let mut b = Bag(vec![]);
    <Bag as Extend<_>>::extend(&mut b, "2 3".parse::<Bag>());
    <Bag as Extend<Bag>>::extend(&mut b, "x".parse::<Bag>());
    <Bag as Extend<i32>>::extend(&mut b, Ok::<i32, String>(4));
    println!("{} {}", Bag::pour(&mut b, Err::<i32, ()>(())), b.pour(Ok::<_, ()>(3)));
    println!("{:?}", b.0);
    let ok: Result<i32, String> = Ok(3);
    for i in &ok { println!("{}", i); }
    for i in ok.clone() { println!("{}", i); }
    for i in ok.iter().chain(&Err::<i32, i32>(2)) { println!("{}", i); }
    println!("{} {}", sum(ok.clone()), looped(ok.clone()));
    println!("{} {}", sum(Err::<i32, ()>(())), looped(Err::<i32, i32>(5)));
    let s: Result<String, i32> = Ok("a".into());
    println!("{} {}", text(&s), text(Some(&"b".to_string())));
    let mut m: Result<i32, ()> = Ok(1);
    change(&mut m);
    for i in &mut m { *i *= 10; }
    let mut o = Some(1);
    change(&mut o);
    change(&mut m);
    change(o.as_mut());
    println!("{:?} {:?}", m, o);
    println!("{:?} {:?}", first(ok.clone()), first(Err::<u8, u8>(1)));
    let v: Vec<i32> = vec![ok, Err("x".into()), Ok(5)].into_iter().flatten().collect();
    println!("{:?}", v);
    let mut w = vec![1];
    w.extend(Ok::<i32, ()>(2));
    w.extend(&Ok::<i32, ()>(4));
    let f: Vec<i32> = w.iter().flat_map(|x| if *x > 1 { Ok(*x) } else { Err(()) }).collect();
    println!("{:?} {:?} {}", w, f, w.iter().zip(Ok::<i32, ()>(7)).count());
}
