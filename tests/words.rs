use std::collections::{BTreeMap, HashSet};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Suit {
    Clubs = 1,
    Hearts = 5,
    Spades,
}
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Card {
    suit: Suit,
    rank: u8,
}
struct Deck {
    cards: Vec<Card>,
}
impl IntoIterator for Deck {
    type Item = Card;
    type IntoIter = std::vec::IntoIter<Card>;
    fn into_iter(self) -> Self::IntoIter {
        self.cards.into_iter()
    }
}
impl std::str::FromStr for Card {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (a, b) = s.split_at(1);
        let suit = match a {
            "C" => Suit::Clubs,
            "H" => Suit::Hearts,
            "S" => Suit::Spades,
            _ => return Err(format!("bad suit {a}")),
        };
        let rank = b.parse::<u8>().map_err(|e| e.to_string())?;
        Ok(Card { suit, rank })
    }
}
struct Stack<T> {
    items: Vec<T>,
}
impl<T: std::fmt::Debug + Clone> Stack<T> {
    fn new() -> Self {
        Self { items: Vec::new() }
    }
    fn push(&mut self, t: T) -> &mut Self {
        self.items.push(t);
        self
    }
    fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }
    fn peek_mut(&mut self) -> Option<&mut T> {
        self.items.last_mut()
    }
}
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() {
        a
    } else {
        b
    }
}
fn apply<F>(f: F, n: i32) -> i32
where
    F: Fn(i32) -> i32,
{
    f(f(n))
}
fn divmod(a: i32, b: i32) -> Option<(i32, i32)> {
    let q = a.checked_div(b)?;
    Some((q, a % b))
}
const PRIMES: [u32; 4] = [2, 3, 5, 7];
static GREETING: &str = "hey #{you} $x";
fn main() {
    let deck = Deck {
        cards: vec![
            Card {
                suit: Suit::Spades,
                rank: 3,
            },
            Card {
                suit: Suit::Clubs,
                rank: 12,
            },
            "H7".parse().unwrap(),
        ],
    };
    let mut sorted: Vec<Card> = Vec::new();
    for c in deck {
        sorted.push(c);
    }
    sorted.sort();
    println!("{:?} {}", sorted, Suit::Spades as i32);
    println!("{:?} {:?}", "X1".parse::<Card>(), "Hx".parse::<Card>());
    let mut s = Stack::new();
    s.push(1).push(2).push(3);
    if let Some(t) = s.peek_mut() {
        *t += 10;
    }
    println!("{:?} {:?}", s.pop(), s.items);
    println!(
        "{} {} {:?} {:?}",
        longest("ab", "abc"),
        apply(|x| x * x, 3),
        divmod(7, 2),
        divmod(1, 0)
    );
    println!("{} {}", PRIMES.iter().map(|p| p.pow(2)).sum::<u32>(), GREETING);
    let text = "It was the best of times, it was the worst of times";
    let mut idx: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, w) in text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .enumerate()
    {
        idx.entry(w.to_lowercase()).or_default().push(i);
    }
    for (w, at) in idx.iter().filter(|(_, v)| v.len() > 1) {
        println!("{w:<6}{at:?}");
    }
    let uniq: HashSet<char> = text.chars().filter(|c| c.is_alphabetic()).collect();
    println!("{}", uniq.len());
    let Some(first) = sorted.first() else {
        panic!("empty")
    };
    println!("{:?}", first);
    let mut arr = [[0u8; 4]; 3];
    for (r, row) in arr.iter_mut().enumerate() {
        for (c, x) in row.iter_mut().enumerate() {
            *x = (r * 4 + c) as u8;
        }
    }
    println!("{:?}", arr);
    let tr: Vec<Vec<u8>> = (0..4).map(|c| arr.iter().map(|r| r[c]).collect()).collect();
    println!("{:?}", tr);
    let mut opt = Some(3);
    if let Some(x) = opt.as_mut() {
        *x += 1;
    }
    let old = opt.replace(9);
    println!("{:?} {:?}", opt, old);
    println!("{:?}", opt.take());
    while let Some(n) = opt {
        opt = if n > 0 { Some(n - 1) } else { None };
    }
    let (mut lo, mut hi) = (0, 100);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if mid * mid < 2000 {
            lo = mid + 1
        } else {
            hi = mid
        }
    }
    println!("{lo}");
    let nested: Vec<i32> = vec![vec![1], vec![], vec![2, 3]].into_iter().flatten().collect();
    println!("{:?}", nested);
    let mut st = String::from("héllo");
    st.insert(1, 'X');
    st.pop();
    println!("{} {:?} {:?}", st, st.find('l'), &st[0..2]);
    let e: Result<u8, _> = u8::try_from(300i32);
    println!("{:?} {}", e.is_err(), i64::from(7i32) + 1);
    println!("{:>5}|{:<5}|{:^5}|{:?}", true, 'x', 1.5, ());
}
