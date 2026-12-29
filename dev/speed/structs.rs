// Small structs that are copied, changed in place and kept in vectors; operators and methods of their own.
use std::ops::{Add, AddAssign, Mul, Sub};

#[derive(Clone, Copy, Debug, PartialEq)]
struct V3 {
    x: f64,
    y: f64,
    z: f64,
}

impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        V3 { x: self.x + o.x, y: self.y + o.y, z: self.z + o.z }
    }
}

impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        V3 { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z }
    }
}

impl Mul<f64> for V3 {
    type Output = V3;
    fn mul(self, k: f64) -> V3 {
        V3 { x: self.x * k, y: self.y * k, z: self.z * k }
    }
}

impl AddAssign for V3 {
    fn add_assign(&mut self, o: V3) {
        *self = *self + o;
    }
}

impl V3 {
    fn dot(self, o: V3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
}

#[derive(Clone, Debug)]
struct Body {
    at: V3,
    speed: V3,
    mass: f64,
}

fn step(bodies: &mut [Body], dt: f64) {
    for i in 0..bodies.len() {
        for j in i + 1..bodies.len() {
            let d = bodies[i].at - bodies[j].at;
            let r2 = d.dot(d);
            let pull = dt / (r2 * r2.sqrt());
            let (mi, mj) = (bodies[i].mass, bodies[j].mass);
            bodies[i].speed += d * (-mj * pull);
            bodies[j].speed += d * (mi * pull);
        }
    }
    for b in bodies.iter_mut() {
        b.at += b.speed * dt;
    }
}

fn energy(bodies: &[Body]) -> f64 {
    let mut e = 0.0;
    for (i, b) in bodies.iter().enumerate() {
        e += 0.5 * b.mass * b.speed.dot(b.speed);
        for c in &bodies[i + 1..] {
            let d = b.at - c.at;
            e -= b.mass * c.mass / d.dot(d).sqrt();
        }
    }
    e
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
struct Card {
    suit: u8,
    rank: u8,
}

fn main() {
    let mut bodies: Vec<Body> = (0..5)
        .map(|i| {
            let k = i as f64;
            Body { at: V3 { x: k * 3.0, y: k * k, z: 1.0 - k }, speed: V3 { x: 0.0, y: 0.1 * k, z: 0.0 }, mass: 10.0 / (1.0 + k) }
        })
        .collect();
    println!("{:.9}", energy(&bodies));
    for _ in 0..8000 {
        step(&mut bodies, 0.001);
    }
    println!("{:.9}", energy(&bodies));
    let mut cards: Vec<Card> = (0..40_000u32).map(|i| Card { suit: (i * 7 % 4) as u8, rank: (i * 31 % 13) as u8 }).collect();
    cards.sort();
    cards.dedup();
    println!("{} {:?}", cards.len(), cards[17]);
}
