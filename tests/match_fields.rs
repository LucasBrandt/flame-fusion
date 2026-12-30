// What a pattern binds is read out of the value field by field. That must not depend on what the variables are called,
// on guards that say no, on what the body does to the value, or on where the value is.
#[derive(Clone, Debug, PartialEq)]
enum Shape {
    Dot,
    Line(i32),
    Rect(i32, i32),
    Named(String, Vec<Shape>),
    Pair(Box<Shape>, Option<i32>),
}
use Shape::*;

// The variable has the name of what is looked at, and the guard says no after it was bound.
fn shadow(x: Shape) -> String {
    match x {
        Line(x) if x > 10 => format!("long {x}"),
        Rect(x, y) if x == y => format!("square {x}"),
        Rect(y, x) if x > 100 => format!("tall {y} {x}"),
        Named(x, _) if x.is_empty() => "nameless".to_string(),
        Line(y) => format!("line {y}"),
        Rect(x, y) => format!("rect {x} {y}"),
        Named(y, x) => format!("{y}: {}", x.len()),
        Pair(x, Some(y)) => format!("pair {:?} {y}", *x),
        Pair(x, None) => format!("alone {:?}", x),
        Dot => "dot".to_string(),
    }
}

struct Holder {
    shape: Shape,
    calls: u32,
}

impl Holder {
    fn next(&mut self) -> Shape {
        self.calls += 1;
        if self.calls % 2 == 0 { Rect(self.calls as i32, 7) } else { Line(self.calls as i32) }
    }

    // What is looked at changes while the variables still have what was there.
    fn turn(&mut self) -> i32 {
        match self.shape {
            Line(n) => {
                self.shape = Rect(n + 1, n);
                n
            }
            Rect(w, h) => {
                self.shape = Named(w.to_string(), vec![Dot]);
                w * 100 + h
            }
            _ => {
                self.shape = Line(1);
                -1
            }
        }
    }

    fn grow(&mut self) {
        match &mut self.shape {
            Named(name, parts) => {
                name.push('!');
                parts.push(Line(parts.len() as i32));
            }
            Line(n) if *n < 5 => *n += 1,
            Line(n) => *n = 0,
            Rect(a, b) => std::mem::swap(a, b),
            Pair(_, Some(n)) => *n *= 2,
            _ => {}
        }
    }
}

fn first(x: Option<Shape>) -> Option<i32> {
    if let Some(x) = x {
        if let Line(x) = x {
            return Some(x);
        } else if let Rect(_, x) = x {
            return Some(-x);
        }
        let Named(x, y) = x else { return None };
        return Some((x.len() + y.len()) as i32);
    }
    None
}

fn codes(r: Result<i32, String>) -> String {
    match r {
        Ok(r) if r < 0 => format!("negative {r}"),
        Ok(n) => format!("fine {n}"),
        Err(r) => format!("bad {r}"),
    }
}

fn walk(mut at: &Shape) -> i32 {
    let mut depth = 0;
    while let Pair(next, _) = at {
        at = next;
        depth += 1;
    }
    match at {
        Line(n) | Rect(_, n) => depth * 1000 + n,
        Dot | Named(..) | Pair(..) => depth,
    }
}

fn main() {
    let named = Named("ab".into(), vec![Dot, Line(3)]);
    let all = [Dot, Line(3), Line(30), Rect(4, 4), Rect(4, 5), Rect(1, 500), Named(String::new(), vec![]), named.clone(), Pair(Box::new(named), None), Pair(Box::new(Dot), Some(1))];
    for s in &all {
        println!("{} {:?} {}", shadow(s.clone()), first(Some(s.clone())), walk(s));
    }
    println!("{:?} {}", first(None), walk(&Pair(Box::new(Pair(Box::new(Line(5)), None)), Some(2))));
    let mut h = Holder { shape: Line(3), calls: 0 };
    let turns: Vec<i32> = (0..5).map(|_| h.turn()).collect();
    println!("{turns:?} {:?}", h.shape);
    let mut seen = Vec::new();
    for _ in 0..3 {
        // Called once, however many arms there are.
        match h.next() {
            Rect(n, m) if n > 100 => seen.push(m),
            Line(calls) => seen.push(calls),
            Rect(n, m) => seen.push(n * m),
            _ => unreachable!(),
        }
    }
    println!("{seen:?} {}", h.calls);
    for s in all {
        h.shape = s;
        h.grow();
        h.grow();
        print!("{:?}; ", h.shape);
    }
    println!();
    println!("{} {} {}", codes(Ok(-1)), codes(Ok(1)), codes(Err("x".into())));
}
