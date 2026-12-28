mod shapes {
    pub mod round {
        #[derive(Debug)]
        pub struct Item {
            pub r: u32,
        }
        impl Item {
            pub fn new(r: u32) -> Self {
                Item { r }
            }
            pub fn area(&self) -> u32 {
                super::scale(self.r * self.r * 3)
            }
        }
        pub fn make() -> Item {
            Item::new(1)
        }
    }
    pub mod square {
        use super::scale;
        #[derive(Debug)]
        pub struct Item {
            pub s: u32,
        }
        pub fn make() -> Item {
            Item { s: 2 }
        }
        impl Item {
            pub fn area(&self) -> u32 {
                scale(self.s * self.s)
            }
        }
    }
    fn scale(n: u32) -> u32 {
        n * crate::FACTOR
    }
    pub enum Kind {
        Round,
        Square,
    }
    pub use self::round::Item as RoundItem;
}
mod util {
    pub fn max(a: i32, b: i32) -> i32 {
        if a > b {
            a
        } else {
            b
        }
    }
    pub const LIMIT: i32 = 5;
    pub mod deep {
        pub const LIMIT: i32 = 50;
        pub fn up() -> i32 {
            super::LIMIT + self::LIMIT + super::super::FACTOR as i32
        }
    }
}
use shapes::{
    round, square,
    Kind::{self, *},
    RoundItem,
};
use util::{deep::*, max as biggest};
const FACTOR: u32 = 10;
#[derive(Debug, PartialEq, Clone, Copy)]
enum Cell {
    Empty,
    Mine,
}
#[derive(Debug)]
struct Range {
    lo: i32,
}
type Res<T> = Result<T, String>;
fn kind(k: Kind) -> &'static str {
    match k {
        Round => "round",
        Square => "square",
    }
}
fn outer(n: i32) -> i32 {
    fn helper(n: i32) -> i32 {
        n + 1
    }
    const K: i32 = 2;
    helper(n) * K
}
fn other(n: i32) -> i32 {
    fn helper(n: i32) -> i32 {
        n * 100
    }
    const K: i32 = 3;
    helper(n) * K
}
fn get(n: i32) -> Res<i32> {
    if n > 0 {
        Ok(n)
    } else {
        Err(format!("{n}"))
    }
}
fn main() {
    println!(
        "{:?} {:?} {} {}",
        round::make(),
        square::make(),
        round::make().area(),
        square::make().area()
    );
    println!("{:?} {}", RoundItem::new(4), kind(Kind::Round));
    println!("{} {} {}", biggest(1, 2), up(), util::LIMIT + LIMIT);
    println!(
        "{:?} {} {:?}",
        [Cell::Empty, Cell::Mine],
        Cell::Mine == Cell::Mine,
        Range { lo: 3 }.lo
    );
    let c = std::cell::Cell::new(4);
    c.set(c.get() + 1);
    println!("{} {} {} {:?} {:?}", c.get(), outer(1), other(1), get(1), get(-1));
}
