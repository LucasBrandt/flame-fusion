// `by_ref` gives the iterator itself, so what only one kind of iterator can do goes through it as well, in a program
// that would notice if lending it dropped anything.
use std::iter::Peekable;
use std::str::{CharIndices, Chars};

struct Loud(u32);
impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn eat<F: Fn(char) -> bool>(it: &mut Peekable<Chars>, f: F) -> String {
    let mut s = String::new();
    while let Some(&c) = it.peek() {
        if f(c) {
            it.next().unwrap();
            s.push(c);
            continue;
        }
        break;
    }
    s
}

fn rest<'a>(it: &mut Chars<'a>) -> &'a str {
    it.as_str()
}

fn place(it: &mut CharIndices) -> (usize, usize) {
    (it.offset(), it.as_str().len())
}

fn left(it: &mut std::vec::IntoIter<Loud>) -> usize {
    it.as_slice().len() + it.len()
}

fn longest(it: &mut std::slice::Iter<i32>) -> i32 {
    *it.as_slice().iter().max().unwrap_or(&0)
}

fn bump(it: &mut Peekable<std::vec::IntoIter<Loud>>) {
    if let Some(x) = it.peek_mut() {
        x.0 += 10;
    }
    match it.peek() {
        Some(x) => println!("next is {}", x.0),
        None => println!("nothing"),
    }
    println!("{}", it.peek().map_or(0, |x| x.0));
}

fn main() {
    let mut a = "ab12c d".chars().peekable();
    println!("{}", eat(a.by_ref(), |c| c.is_alphabetic()));
    println!("{}", eat(&mut a.by_ref(), |c| c.is_numeric()));
    println!("{:?} {:?}", a.by_ref().next_if_eq(&'c'), a.by_ref().next_if_eq(&'x'));
    println!("{:?} {:?}", a.by_ref().next_if(|c| *c == ' '), a.by_ref().peek());
    if let Some(c) = a.by_ref().peek_mut() {
        *c = 'z';
    }
    println!("{:?}", a.by_ref().by_ref().collect::<String>());
    println!("{:?}", a.by_ref().peek().is_none());

    let mut b = "héllo".chars();
    b.by_ref().next();
    println!("{} {}", rest(b.by_ref()), b.by_ref().as_str());
    println!("{}", b.by_ref().take(2).collect::<String>());
    println!("{}", rest(&mut b));

    let mut c = "héllo".char_indices();
    c.by_ref().nth(1);
    println!("{:?}", place(c.by_ref()));
    println!("{}", c.by_ref().offset());

    let mut d = vec![Loud(1), Loud(2), Loud(3), Loud(4), Loud(5)].into_iter();
    println!("{}", left(d.by_ref()));
    for x in d.by_ref().take(1) {
        println!("got {}", x.0);
    }
    println!("{} {}", left(d.by_ref()), d.by_ref().as_slice()[0].0);
    d.by_ref().as_mut_slice()[0].0 += 5;
    let mut e = d.peekable();
    bump(e.by_ref());
    println!("{}", e.by_ref().next_if(|x| x.0 > 100).is_some());
    drop(e.by_ref().next());
    println!("{}", e.by_ref().count());

    let f = [3, 9, 4];
    let mut g = f.iter();
    println!("{}", longest(g.by_ref()));
    g.by_ref().nth(1);
    println!("{} {}", longest(g.by_ref()), g.by_ref().len());

    let mut h = "a,b,c".split(',');
    h.by_ref().next();
    println!("{:?}", h.by_ref().last());
    let mut i = (1..4).chain(7..9);
    println!("{:?} {:?}", i.by_ref().next_back(), i.by_ref().rev().next());
    let mut j = "x y z".split_whitespace().rev();
    println!("{:?} {:?}", j.by_ref().next(), j.by_ref().next_back());
}
