// What goes through a Result drops the error there and then.
struct Loud(i32);
impl Drop for Loud { fn drop(&mut self) { println!("drop {}", self.0); } }
fn fail(n: i32) -> Result<i32, Loud> { if n > 5 { Ok(n) } else { Err(Loud(n)) } }
fn go<I: IntoIterator<Item = i32>>(items: I) { println!("go"); for i in items { println!("got {}", i); } println!("gone"); }
fn main() {
    println!("ok"); let a = fail(1).ok(); println!("{:?}", a);
    println!("into_iter"); let i = fail(2).into_iter(); println!("made"); println!("{}", i.count());
    println!("flatten"); let v: Vec<i32> = vec![fail(3), fail(7), fail(4)].into_iter().flatten().collect(); println!("{:?}", v);
    println!("flat_map"); let v: Vec<i32> = (4..7).flat_map(fail).collect(); println!("{:?}", v);
    println!("extend"); let mut v = vec![1]; v.extend(fail(5)); v.extend(fail(6)); println!("{:?}", v);
    println!("chain"); let c = v.iter().copied().chain(fail(3)); println!("made"); println!("{}", c.sum::<i32>());
    println!("generic"); go(fail(4)); go(fail(8));
    println!("filter_map"); let v: Vec<i32> = (4..7).filter_map(|n| fail(n).ok()).collect(); println!("{:?}", v);
    println!("for"); for x in fail(1) { println!("{}", x); }
    let r = fail(2); for x in r { println!("{}", x); }
    println!("both");
    let l = |n: i32| -> Result<Loud, Loud> { if n % 2 == 0 { Ok(Loud(n)) } else { Err(Loud(n)) } };
    let mut i = vec![l(1), l(2), l(4), l(3)].into_iter().flatten(); println!("{:?}", i.size_hint()); println!("{}", i.next().unwrap().0); println!("half"); drop(i);
    let i = (1..6).map(l).flatten(); println!("{:?}", i.size_hint()); println!("{}", i.rev().map(|x| x.0).sum::<i32>());
    println!("zip"); println!("{}", vec![1, 2].into_iter().zip(l(5)).count()); println!("{}", vec![1, 2].into_iter().zip(l(6)).count());
    fn each<I: IntoIterator<Item = Loud>>(items: I) { let mut i = items.into_iter(); println!("into"); if let Some(x) = i.next() { println!("one {}", x.0); } println!("out"); }
    each(l(7)); each(l(8)); each(Some(l(9)).into_iter().flatten());
    let nested = vec![Ok(vec![l(1), l(2)]), Err(Loud(3))]; for x in nested.into_iter().flatten().flatten().flatten() { println!("x {}", x.0); }
    println!("end");
}
