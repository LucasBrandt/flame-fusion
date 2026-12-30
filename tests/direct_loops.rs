// Loops over lists that need no iterator, conditions that take a value apart, and texts that are looked for in others.
use std::collections::VecDeque;

#[derive(Debug, Clone, PartialEq)]
enum Shape {
    Dot,
    Line(i32),
    Box2(i32, String),
    Next(Box<Shape>),
}
use Shape::*;

struct Grid {
    rows: Vec<Vec<i32>>,
    names: Vec<String>,
    fixed: [u8; 4],
}

impl Grid {
    fn sums(&mut self) -> Vec<(String, i32)> {
        let mut out = Vec::new();
        for (row, name) in self.rows.iter().zip(&self.names) {
            if row.is_empty() {
                continue;
            }
            out.push((name.clone(), row.iter().sum()));
        }
        for (row, name) in self.rows.iter_mut().zip(self.names.iter()) {
            row.push(name.len() as i32);
        }
        for (i, (row, name)) in self.rows.iter().zip(self.names.iter()).enumerate() {
            out.push((format!("{i}{name}"), row.len() as i32));
        }
        out
    }

    fn last_small(&self) -> Option<(usize, u8)> {
        for (i, &b) in self.fixed.iter().enumerate() {
            if b == 0 {
                return Some((i, b));
            }
        }
        for b in self.fixed.iter().rev() {
            if *b < 5 {
                return Some((99, *b));
            }
        }
        None
    }
}

// Whoever has the name first.
struct Odd(Vec<i32>);
impl Odd {
    fn iter(&self) -> std::vec::IntoIter<i32> {
        self.0.iter().map(|x| x * 10).collect::<Vec<_>>().into_iter()
    }
}

fn pairs(a: &[(i32, char)], b: &[&str]) -> String {
    let mut s = String::new();
    for ((n, c), t) in a.iter().zip(b) {
        s += &format!("{n}{c}{t} ");
    }
    for (at, (n, c)) in a.iter().enumerate() {
        s += &format!("{at}:{n}{c} ");
    }
    for (n, c) in a.iter().rev() {
        s += &format!("{c}{n} ");
    }
    for pair in a.iter().rev().zip(b.iter()) {
        s += &format!("{:?} ", pair);
    }
    s
}

fn kind(s: &Shape, limit: i32) -> &'static str {
    if matches!(s, Line(n) if *n > limit) {
        "long"
    } else if matches!(s, Box2(n, t) if *n > limit && t.starts_with('x') || t.contains("yy")) {
        "marked"
    } else if matches!(s, Next(inner) if matches!(&**inner, Line(n) if *n == limit)) {
        "hidden"
    } else if !matches!(s, Dot | Next(_)) && matches!(s, Line(_) | Box2(_, _)) {
        "plain"
    } else {
        "other"
    }
}

fn depth(mut s: &Shape) -> usize {
    let mut n = 0;
    while let Next(inner) = s {
        s = inner;
        n += 1;
    }
    n
}

fn find(s: &str, part: &str, own: &String, c: char) -> [bool; 9] {
    const DOT: &str = ".";
    [
        s.starts_with(part), s.ends_with(own), s.contains(own.as_str()), s.starts_with(c), s.contains(c),
        s.contains(DOT), s.starts_with('\\'), s.ends_with('"'), s.starts_with(""),
    ]
}

fn main() {
    let mut g = Grid { rows: vec![vec![1, 2], vec![], vec![5], vec![7]], names: vec!["a".into(), "bb".into(), "ccc".into()], fixed: [9, 3, 8, 7] };
    println!("{:?}", g.sums());
    println!("{:?} {:?}", g.rows, g.last_small());
    g.fixed[2] = 0;
    println!("{:?}", g.last_small());
    println!("{}", pairs(&[(1, 'a'), (2, 'b'), (3, 'c')], &["x", "y"]));
    println!("{}", pairs(&[(1, 'a'), (2, 'b'), (3, 'c')][1..], &["x", "y", "z"][..1]));

    let odd = Odd(vec![1, 2, 3]);
    for (i, x) in odd.iter().enumerate() {
        print!("{i}={x} ");
    }
    for x in odd.iter().rev() {
        print!("{x} ");
    }
    let ring: VecDeque<i32> = (1..4).collect();
    for (a, b) in ring.iter().zip(ring.iter().rev()) {
        print!("{a}{b} ");
    }
    println!();

    let words = vec!["one", "two", "three", "four"];
    let mut seen = Vec::new();
    'outer: for (i, w) in words.iter().enumerate() {
        for (j, v) in words.iter().enumerate() {
            if j > i {
                continue 'outer;
            }
            if v.len() > 4 {
                break 'outer;
            }
            seen.push(format!("{w}{v}{}", i * j));
        }
    }
    println!("{seen:?}");
    let i = 7;
    for (i, _) in words.iter().enumerate().skip(2) {
        print!("{i} ");
    }
    for (_, w) in words.iter().enumerate() {
        print!("{w} ");
    }
    println!("{i}");

    let all = [Dot, Line(3), Line(1), Box2(5, "x1".into()), Box2(0, "ayy".into()), Box2(5, "z".into()), Next(Box::new(Line(2))), Next(Box::new(Next(Box::new(Dot))))];
    for s in &all {
        print!("{} {}; ", kind(s, 2), depth(s));
    }
    println!();
    println!("{:?}", find("a.b.c", "a.", &"c".to_string(), 'a'));
    println!("{:?}", find("\\q\"", "", &"\"".to_string(), 'q'));
    println!("{:?}", find("", "a", &"".to_string(), '.'));
}
