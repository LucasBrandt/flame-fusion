use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
enum Shape {
    Circle { r: f64 },
    Rect { w: f64, h: f64 },
    Unit,
}

trait Area {
    fn area(&self) -> f64;
    fn describe(&self) -> String {
        format!("something with area {:.2}", self.area())
    }
}

impl Area for Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { r } => std::f64::consts::PI * r * r,
            Shape::Rect { w, h } => w * h,
            Shape::Unit => 1.0,
        }
    }
}

struct Matz {
    nice: bool,
}

impl fmt::Display for Matz {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Matz is {}", if self.nice { "nice" } else { "still nice" })
    }
}

fn parse_sum(input: &str) -> Result<i32, std::num::ParseIntError> {
    let mut total = 0;
    for part in input.split(',') {
        let n: i32 = part.trim().parse()?;
        total += n;
    }
    Ok(total)
}

fn bump(n: &mut i32) {
    *n += 1;
}

fn main() {
    let shapes = vec![
        Shape::Circle { r: 2.0 },
        Shape::Rect { w: 3.0, h: 4.5 },
        Shape::Unit,
    ];
    for s in &shapes {
        println!("{:?}: {}", s, s.describe());
    }

    let mut counts: HashMap<char, usize> = HashMap::new();
    for c in "oxidation is just rust with extra steps"
        .chars()
        .filter(|c| c.is_alphabetic())
    {
        *counts.entry(c).or_insert(0) += 1;
    }
    let mut top: Vec<_> = counts.into_iter().collect();
    top.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    println!("{:?}", &top[..3].iter().map(|(c, _)| *c).collect::<Vec<char>>());

    let mut n = 41;
    bump(&mut n);
    println!("{n} {:>6}|{:<6}|{:^6}|{:06.2}", "a", "b", "c", 3.14159);

    println!("{:?}", parse_sum("1, 2, 39"));
    match parse_sum("1, two") {
        Ok(n) => println!("{}", n),
        Err(e) => println!("error: {}", e),
    }
    println!("{}", Matz { nice: true });
}
