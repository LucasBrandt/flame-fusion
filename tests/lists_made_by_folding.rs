// In which order what is skipped is dropped: a LinkedList folds what it is made of, a Vec may ask for one after the other.
use std::collections::*;
struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
fn ds(n: i32) -> Vec<D> { (0..n).map(D).collect() }
fn main() { std::panic::set_hook(Box::new(|_| {})); more();
    let mut it = ds(3).into_iter().rev().skip(2); let v = it.by_ref().collect::<Vec<_>>(); println!("a {}", v.len());
    let mut it = ds(3).into_iter().rev().skip(2); let v = it.by_ref().collect::<LinkedList<_>>(); println!("b {}", v.len());
    let mut it = ds(3).into_iter().rev().skip(2); let v = it.collect::<LinkedList<_>>(); println!("c {}", v.len());
    let mut it = ds(3).into_iter().rev().skip(2); let v = it.collect::<Vec<_>>(); println!("d {}", v.len());
    let mut it = ds(3).into_iter().rev().skip(2).peekable(); let v = it.by_ref().collect::<LinkedList<_>>(); println!("e {}", v.len());
    let mut it = ds(3).into_iter().rev().skip(2).peekable(); let v = it.by_ref().collect::<Vec<_>>(); println!("f {}", v.len());
    let mut it = ds(3).into_iter().rev().skip(2); for x in it.by_ref() { print!("x{} ", x.0); } println!("g");
    let mut it = ds(3).into_iter().rev().skip(2); it.by_ref().for_each(|x| print!("x{} ", x.0)); println!("h");
    let mut it = ds(3).into_iter().rev().skip(2); println!("i {}", it.by_ref().count());
    let mut it = ds(3).into_iter().rev().skip(2); println!("j {}", it.by_ref().map(|d| d.0).sum::<i32>());
    let mut it = ds(3).into_iter().rev().skip(2); let v = it.by_ref().map(|x| x).collect::<LinkedList<_>>(); println!("k {}", v.len());
    let mut it = ds(3).into_iter().rev().skip(2); let v = it.by_ref().collect::<VecDeque<_>>(); println!("l {}", v.len());
}
fn more() {
    let v = ds(4).into_iter().rev().skip(2).map(|x| if x.0 == 1 { Ok(x) } else { Err(x) }).collect::<Result<LinkedList<_>, D>>(); println!("m {}", v.is_ok());
    let v = ds(4).into_iter().rev().skip(2).map(|x| if x.0 < 9 { Some(x) } else { None }).collect::<Option<LinkedList<_>>>(); println!("n {}", v.is_some());
    let r = std::panic::catch_unwind(|| ds(5).into_iter().rev().skip(2).map(|x| if x.0 == 0 { panic!() } else { x }).collect::<LinkedList<_>>().len()); println!("o {}", r.is_ok());
    let r = std::panic::catch_unwind(|| { let mut i = ds(6).into_iter().rev().skip(2).peekable(); let l = i.by_ref().map(|x| if x.0 == 1 { panic!() } else { x }).collect::<LinkedList<_>>(); l.len() }); println!("p {}", r.is_ok());
    let l = LinkedList::from_iter(ds(3).into_iter().rev().skip(2)); println!("q {}", l.len());
    let mut l = LinkedList::new(); l.extend(ds(3).into_iter().rev().skip(2)); println!("r {}", l.len());
    let v: LinkedList<D> = ds(3).into_iter().rev().skip(2).chain(ds(4).into_iter().rev().skip(3)).collect(); println!("s {}", v.len());
}
