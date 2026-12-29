//! EnumIter, EnumCount, VariantNames, VariantArray and FromRepr on a deck of cards.
use strum::{EnumCount, EnumIter, FromRepr, IntoEnumIterator, VariantArray, VariantNames};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, EnumIter, EnumCount, VariantArray, VariantNames)]
enum Suit {
    Clubs,
    Diamonds,
    Hearts,
    Spades,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, EnumIter, EnumCount, FromRepr)]
#[repr(u8)]
enum Rank {
    Two = 2,
    Three,
    Four,
    Ten = 10,
    Jack,
    Queen,
    King,
    Ace,
}

#[derive(Debug, Default, Clone, PartialEq, EnumIter, EnumCount, VariantNames)]
#[strum(serialize_all = "snake_case")]
#[allow(dead_code)]
enum Shape {
    #[default]
    Empty,
    Circle(f64),
    #[strum(disabled)]
    Hidden,
    Rectangle { width: u32, height: u32 },
    #[strum(serialize = "poly", serialize = "polygon-shape")]
    Polygon(Vec<(i32, i32)>, bool),
}

#[derive(Debug, FromRepr, PartialEq)]
#[repr(i16)]
enum ErrorCode {
    Unknown = -1,
    Success,
    Payload(u8, char) = 100,
    Named { detail: String },
}

fn count_of<E: EnumCount + IntoEnumIterator>() -> (usize, usize) {
    (E::COUNT, E::iter().count())
}

fn histogram<E: IntoEnumIterator + PartialEq + std::fmt::Debug>(items: &[E]) -> Vec<String> {
    E::iter().map(|e| format!("{e:?}:{}", items.iter().filter(|i| **i == e).count())).collect()
}

struct Table([[u16; Rank::COUNT]; Suit::COUNT]);

fn main() {
    println!("{} suits: {}", Suit::COUNT, <Suit as VariantNames>::VARIANTS.join(", "));
    println!("{:?}", <Suit as VariantArray>::VARIANTS);

    let deck: Vec<(Suit, Rank)> = Suit::iter().flat_map(|s| Rank::iter().map(move |r| (r, s))).map(|(r, s)| (s, r)).collect();
    println!("{} cards, first {:?}, last {:?}", deck.len(), deck[0], deck[deck.len() - 1]);
    let hand: Vec<Suit> = deck.iter().step_by(5).map(|c| c.0).collect();
    println!("{:?} -> {}", hand, histogram(&hand).join(" "));

    let mut table = Table([[0; Rank::COUNT]; Suit::COUNT]);
    for (i, (suit, rank)) in deck.iter().enumerate() {
        let column = Rank::iter().position(|r| r == *rank).unwrap();
        table.0[*suit as usize][column] = (i * *rank as usize) as u16;
    }
    for (suit, row) in Suit::iter().zip(&table.0) {
        println!("{:<9}{}", format!("{suit:?}"), row.iter().map(|n| format!("{n:>5}")).collect::<String>());
    }

    let mut iter = Rank::iter();
    println!("{:?} {:?} {:?} len={}", iter.next(), iter.next_back(), iter.nth(1), iter.len());
    println!("{:?} rest={:?}", iter.size_hint(), iter.clone().collect::<Vec<_>>());
    println!("{:?} {:?}", iter.nth(50), iter.next());
    println!("{:?}", Rank::iter().rev().skip_while(|r| *r > Rank::Jack).collect::<Vec<_>>());
    println!("{:?}", Rank::iter());
    println!("cycle {:?}", Suit::iter().cycle().skip(3).take(3).collect::<Vec<_>>());

    println!("{:?}", Shape::iter().collect::<Vec<_>>());
    println!("{:?} {:?} {:?}", Shape::VARIANTS, count_of::<Shape>(), count_of::<Rank>());

    for n in [1u8, 2, 4, 5, 10, 14, 15] {
        println!("rank {n}: {:?}", Rank::from_repr(n));
    }
    for n in [-2i16, -1, 0, 100, 101, 102] {
        println!("code {n}: {:?}", ErrorCode::from_repr(n));
    }
    const JACK: Option<Rank> = Rank::from_repr(11);
    println!("{JACK:?}");

    let score: u32 = "2 4 11 14 9".split(' ').map(|t| t.parse::<u8>().unwrap()).map(|n| {
        Rank::from_repr(n).unwrap_or_else(|| {
            eprintln!("no rank has value {n}");
            std::process::exit(9)
        }) as u32
    }).inspect(|v| println!("adding {v}")).sum();
    println!("score {score}");
}
