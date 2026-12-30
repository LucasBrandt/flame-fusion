// The clones of an enum may be one object as long as nobody can tell. Each function here could.
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Debug, PartialEq)]
struct Tag {
    name: String,
    marks: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
enum Tree {
    Leaf,
    Name(String),
    List(Vec<Tree>),
    Both(Box<Tree>, Box<Tree>),
    Tagged { tag: Tag, inner: Box<Tree> },
    Pair((String, Vec<i32>), Option<String>),
    Map(BTreeMap<String, Vec<i32>>),
}
use Tree::*;

#[derive(Clone, Debug, PartialEq)]
enum Outer {
    One(Tree),
    Many(HashMap<u8, Tree>),
}

// Moved out and changed.
fn longer(t: Tree) -> Tree {
    match t {
        Leaf => Name("leaf".to_string()),
        Name(mut n) => {
            n.push_str("++");
            Name(n)
        }
        List(items) => {
            let mut all = items;
            all.push(Leaf);
            List(all)
        }
        Both(a, b) => Both(Box::new(longer(*a)), Box::new(longer(*b))),
        Tagged { mut tag, inner } => {
            tag.name.insert(0, '#');
            let marks = &mut tag.marks;
            marks.push(9);
            Tagged { tag, inner: Box::new(longer(*inner)) }
        }
        Pair(both, o) => {
            let (mut s, mut v) = both;
            v.push(s.len() as i32);
            s.clear();
            Pair((s, v), o.map(|mut o| { o.push('?'); o }))
        }
        Map(mut m) => {
            m.entry("new".to_string()).or_default().push(1);
            for v in m.values_mut() {
                v.push(0);
            }
            Map(m)
        }
    }
}

// What is moved out is only looked at, or given on to somebody who changes it.
fn keep(t: Tree, seen: &mut Vec<String>, lists: &mut Vec<Vec<Tree>>) -> usize {
    match t {
        Name(n) if n.len() > 100 => 0,
        Name(n) => {
            let size = n.len();
            seen.push(n);
            seen.last_mut().unwrap().push('!');
            size
        }
        List(items) => {
            lists.push(items);
            let last = lists.last_mut().unwrap();
            last.reverse();
            last.len()
        }
        Pair(p, Some(o)) => p.0.len() + p.1.len() + o.len(),
        other => format!("{other:?}").len(),
    }
}

fn taken(o: Outer) -> Vec<Tree> {
    if let Outer::One(t) = o {
        let Name(mut n) = t else { return Vec::new() };
        n.insert(0, '<');
        return vec![Name(n)];
    }
    let Outer::Many(m) = o else { return Vec::new() };
    let mut all: Vec<(u8, Tree)> = m.into_iter().collect();
    all.sort_by_key(|x| x.0);
    all.into_iter().map(|(_, t)| longer(t)).collect()
}

// Taken apart in one go.
#[derive(Clone, Debug)]
enum Deep {
    A((String, Vec<u8>)),
    B(Inner),
}
#[derive(Clone, Debug)]
enum Inner {
    Text(String),
    Tag(Tag),
}

fn deep(d: Deep) -> Deep {
    match d {
        Deep::A((mut s, v)) => {
            s.push('a');
            Deep::A((s, v))
        }
        Deep::B(Inner::Text(mut s)) => {
            s.push('b');
            Deep::B(Inner::Text(s))
        }
        Deep::B(Inner::Tag(Tag { mut name, marks })) => {
            name.push('c');
            Deep::B(Inner::Tag(Tag { name, marks }))
        }
    }
}

// Changed where it is: this type cannot share.
#[derive(Clone, Debug, PartialEq)]
enum State {
    Idle,
    Busy(Vec<u32>, String),
}

impl State {
    fn step(&mut self) {
        match self {
            State::Idle => *self = State::Busy(vec![1], "x".to_string()),
            State::Busy(v, s) if v.len() < 3 => {
                v.push(v.len() as u32);
                s.push('y');
            }
            State::Busy(..) => *self = State::Idle,
        }
    }
}

// Its own clone counts.
#[derive(Debug)]
struct Counted(u32);
impl Clone for Counted {
    fn clone(&self) -> Counted {
        Counted(self.0 + 1)
    }
}
#[derive(Clone, Debug)]
enum Holds {
    It(Counted),
    Text(String),
}

fn main() {
    let tag = Tag { name: "t".to_string(), marks: vec![1, 2] };
    let mut map = BTreeMap::new();
    map.insert("a".to_string(), vec![1]);
    let all = vec![
        Leaf,
        Name("n".to_string()),
        List(vec![Name("in".to_string()), Leaf]),
        Both(Box::new(Name("l".to_string())), Box::new(List(vec![]))),
        Tagged { tag, inner: Box::new(Name("i".to_string())) },
        Pair(("p".to_string(), vec![5]), Some("o".to_string())),
        Map(map),
    ];
    let whole = List(all.clone());
    let mut seen = Vec::new();
    let mut lists = Vec::new();
    for t in &all {
        let once = longer(t.clone());
        let twice = longer(once.clone());
        println!("{:?}\n  {:?}\n  {:?}", t, once, twice);
        println!("  {} {}", keep(t.clone(), &mut seen, &mut lists), t == &t.clone());
    }
    println!("{seen:?} {lists:?}");
    println!("{}", whole == List(all.clone()));

    let copy = whole.clone();
    if let List(mut items) = copy {
        items.truncate(2);
        items[1] = Leaf;
        println!("{items:?}");
    }
    println!("{}", whole == List(all.clone()));

    let one = Outer::One(all[1].clone());
    let many = Outer::Many(all.iter().cloned().enumerate().map(|(i, t)| (i as u8, t)).collect());
    println!("{:?} {:?}", taken(one.clone()), one);
    println!("{:?}", taken(many.clone()).len());
    println!("{}", many == Outer::Many(all.iter().cloned().enumerate().map(|(i, t)| (i as u8, t)).collect()));
    println!("{:?}", taken(many)[4]);

    let mut s = State::Idle;
    let mut history = Vec::new();
    for _ in 0..6 {
        history.push(s.clone());
        s.step();
    }
    println!("{history:?}");

    for d in [Deep::A(("x".into(), vec![1])), Deep::B(Inner::Text("y".into())), Deep::B(Inner::Tag(Tag { name: "z".into(), marks: vec![] }))] {
        println!("{:?} {:?} {d:?}", deep(d.clone()), deep(deep(d.clone())));
    }

    let h = Holds::It(Counted(0));
    let g = h.clone().clone();
    println!("{h:?} {g:?} {:?}", Holds::Text("t".into()).clone());
    println!("{:?}", all);
}
