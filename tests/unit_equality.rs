// Variants without fields are compared by identity where that is what their type means, and only there.
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Plain {
    A,
    B,
    C(u8),
}

// Its own idea of equality.
#[derive(Clone, Copy, Debug)]
enum Loose {
    Red,
    Pink,
    Blue,
}
impl PartialEq for Loose {
    fn eq(&self, o: &Loose) -> bool {
        println!("  eq {:?} {:?}", self, o);
        matches!((self, o), (Loose::Blue, Loose::Blue) | (Loose::Red | Loose::Pink, Loose::Red | Loose::Pink))
    }
}

// Two versions of a generic enum.
#[derive(Clone, Debug, PartialEq)]
enum Tree<T> {
    Leaf,
    Node(T, Box<Tree<T>>),
}
trait Name {
    fn name(&self) -> String;
}
impl Name for Tree<i32> {
    fn name(&self) -> String {
        match self {
            Tree::Leaf => "int leaf".to_string(),
            Tree::Node(n, t) => format!("{} on {}", n, t.name()),
        }
    }
}
impl Name for Tree<String> {
    fn name(&self) -> String {
        match self {
            Tree::Leaf => "text leaf".to_string(),
            Tree::Node(n, t) => format!("{:?} under {}", n, t.name()),
        }
    }
}

// Cloning that somebody can see.
#[derive(Debug, PartialEq)]
enum Seen {
    Here,
    There(String),
}
impl Clone for Seen {
    fn clone(&self) -> Seen {
        println!("  clone {:?}", self);
        match self {
            Seen::Here => Seen::Here,
            Seen::There(s) => Seen::There(s.clone()),
        }
    }
}

fn same<T: PartialEq>(a: &T, b: &T) -> bool {
    a == b && !(a != b)
}

fn main() {
    let list = [Plain::A, Plain::B, Plain::C(1), Plain::C(2), Plain::A];
    for x in &list {
        println!("{:?}", list.iter().map(|y| same(x, y)).collect::<Vec<_>>());
    }
    println!("{:?}", list.iter().collect::<HashSet<_>>().len());
    println!("{:?} {:?}", list.iter().position(|x| *x == Plain::B), list.contains(&Plain::C(2)));
    let mut seen = HashMap::new();
    for x in list {
        *seen.entry(x).or_insert(0) += 1;
    }
    println!("{} {}", seen[&Plain::A], Plain::A < Plain::B);

    println!("{} {}", Loose::Red == Loose::Pink, Loose::Red != Loose::Blue);
    println!("{} {}", same(&Loose::Blue, &Loose::Blue), [Loose::Red, Loose::Blue] == [Loose::Pink, Loose::Red]);
    println!("{}", Some(Loose::Red) == Some(Loose::Pink));

    let t = Tree::Node(1, Box::new(Tree::Leaf));
    let u = Tree::Node("x".to_string(), Box::new(Tree::Leaf));
    println!("{} | {} | {} {}", t.name(), u.name(), t == t.clone(), same(&Tree::<i32>::Leaf, &Tree::Leaf));
    if let Tree::Node(_, rest) = &u {
        println!("{} {}", **rest == Tree::Leaf, **rest != u);
    }

    let s = [Seen::Here, Seen::There("there".to_string())];
    let c = s.clone();
    println!("{}", s == c);
}
