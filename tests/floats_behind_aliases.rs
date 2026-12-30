// A NaN is not equal to itself, however the type that holds it is written.
use std::cell::Cell;

type Real = f64;
type Pair<T> = (T, T);

#[derive(Debug, PartialEq, Clone, Copy)]
struct Point {
    x: Real,
}

#[derive(Debug, PartialEq, Clone)]
struct Holder<T> {
    inside: Option<Pair<T>>,
}

#[derive(Debug, PartialEq, Clone)]
enum Shape {
    Dot(Point),
    Empty,
}

// Counts how often it is asked, and is never equal.
#[derive(Debug, Clone)]
struct Odd(i32);

thread_local!(static ASKED: Cell<i32> = const { Cell::new(0) });

impl PartialEq for Odd {
    fn eq(&self, _: &Odd) -> bool {
        ASKED.with(|a| a.set(a.get() + 1));
        false
    }
}

type Odds = Vec<Odd>;

#[derive(Debug, PartialEq, Clone)]
struct Bag {
    odds: Odds,
}

fn main() {
    let p = Point { x: Real::NAN };
    let points = vec![p, Point { x: 1.0 }];
    println!("{}", points == points);
    println!("{}", points[1..] == points[1..]);
    println!("{}", points.contains(&points[0]));
    let shapes = [Shape::Dot(p), Shape::Empty];
    println!("{} {}", shapes == shapes, shapes[1] == shapes[1]);
    let held = Holder { inside: Some((Real::NAN, 0.0)) };
    let some = Some(&held);
    println!("{} {}", held == held, some == some);
    let whole = Holder { inside: Some((1, 2)) };
    println!("{}", vec![&whole] == vec![&whole]);
    let bags = vec![Bag { odds: vec![Odd(1), Odd(2)] }];
    println!("{} {}", bags == bags, Some(&bags[0]) == bags.first());
    println!("asked {} times, {}", ASKED.with(|a| a.get()), bags[0].odds[0].0);
}
