// Texas hold'em: hand ranking by derived ordering, showdowns with side pots, exact equity.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u8)]
enum Rank { Two = 2, Three, Four, Five, Six, Seven, Eight, Nine, Ten, Jack, Queen, King, Ace }

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
enum Suit { Clubs, Diamonds, Hearts, Spades }

impl Rank {
    const ALL: [Rank; 13] = {
        use Rank::*;
        [Two, Three, Four, Five, Six, Seven, Eight, Nine, Ten, Jack, Queen, King, Ace]
    };
    const LETTERS: &'static str = "23456789TJQKA";
    fn letter(self) -> char { Self::LETTERS.as_bytes()[self as usize - 2] as char }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Card { rank: Rank, suit: Suit }

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let suit = match self.suit { Suit::Clubs => '♣', Suit::Diamonds => '♦', Suit::Hearts => '♥', Suit::Spades => '♠' };
        write!(f, "{}{}", self.rank.letter(), suit)
    }
}
impl fmt::Debug for Card {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{self}") }
}

#[derive(Debug, PartialEq, Eq)]
enum CardError { Length(usize), Rank(char), Suit(char) }

impl FromStr for Card {
    type Err = CardError;
    fn from_str(s: &str) -> Result<Card, CardError> {
        let cs: Vec<char> = s.chars().collect();
        let &[r, s] = &cs[..] else { return Err(CardError::Length(cs.len())) };
        let rank = Rank::LETTERS.find(r.to_ascii_uppercase()).map(|i| Rank::ALL[i]).ok_or(CardError::Rank(r))?;
        let suit = match s { 'c' => Suit::Clubs, 'd' => Suit::Diamonds, 'h' => Suit::Hearts, 's' => Suit::Spades, _ => return Err(CardError::Suit(s)) };
        Ok(Card { rank, suit })
    }
}

fn cards(s: &str) -> Vec<Card> {
    s.split_whitespace().map(|c| c.parse().unwrap_or_else(|e| panic!("{c}: {e:?}"))).collect()
}

/// The order of the variants is the ranking of poker hands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Hand {
    HighCard([Rank; 5]),
    Pair { pair: Rank, kickers: [Rank; 3] },
    TwoPair { high: Rank, low: Rank, kicker: Rank },
    Trips(Rank, [Rank; 2]),
    Straight(Rank),
    Flush([Rank; 5]),
    FullHouse { trips: Rank, pair: Rank },
    Quads(Rank, Rank),
    StraightFlush(Rank),
}

impl fmt::Display for Hand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Hand::HighCard([r, ..]) => write!(f, "{r:?} high"),
            Hand::Pair { pair, .. } => write!(f, "pair of {pair:?}s"),
            Hand::TwoPair { high, low, kicker } => write!(f, "{high:?}s and {low:?}s, {kicker:?} kicker"),
            Hand::Trips(r, _) => write!(f, "three {r:?}s"),
            Hand::Straight(r) => write!(f, "{r:?}-high straight"),
            Hand::Flush([r, ..]) => write!(f, "{r:?}-high flush"),
            Hand::FullHouse { trips, pair } => write!(f, "{trips:?}s full of {pair:?}s"),
            Hand::Quads(r, _) => write!(f, "four {r:?}s"),
            Hand::StraightFlush(Rank::Ace) => f.write_str("royal flush"),
            Hand::StraightFlush(r) => write!(f, "{r:?}-high straight flush"),
        }
    }
}

fn straight(mask: u16) -> Option<Rank> {
    // bit 1 doubles the ace so that the wheel works
    let mask = mask | (mask >> 14 & 1) << 1;
    (5..=14).rev().find(|&top| mask >> (top - 4) & 0x1f == 0x1f).map(|top| Rank::ALL[top - 2])
}

fn best_hand(cards: &[Card]) -> Hand {
    assert!((5..=7).contains(&cards.len()));
    let mut counts = [0u8; 15];
    let mut suits = [0u16; 4];
    for c in cards {
        counts[c.rank as usize] += 1;
        suits[c.suit as usize] |= 1 << c.rank as u8;
    }
    let mask: u16 = suits.iter().fold(0, |a, b| a | b);
    let top = |mask: u16| Rank::ALL.into_iter().rev().filter(move |r| mask >> *r as u8 & 1 == 1);
    let flush = suits.iter().find(|s| s.count_ones() >= 5);
    if let Some(r) = flush.and_then(|&s| straight(s)) {
        return Hand::StraightFlush(r);
    }
    let mut groups: Vec<(u8, Rank)> = top(mask).map(|r| (counts[r as usize], r)).collect();
    groups.sort_by_key(|&g| Reverse(g));
    let kicker = |not: &[Rank]| top(mask).filter(|r| !not.contains(r)).collect::<Vec<_>>();
    match groups[..] {
        [(4, r), ..] => Hand::Quads(r, kicker(&[r])[0]),
        [(3, t), (2 | 3, p), ..] => Hand::FullHouse { trips: t, pair: p },
        _ if flush.is_some() => {
            let v: Vec<Rank> = top(*flush.unwrap()).take(5).collect();
            Hand::Flush(v.try_into().unwrap())
        }
        _ if straight(mask).is_some() => Hand::Straight(straight(mask).unwrap()),
        [(3, t), ..] => Hand::Trips(t, kicker(&[t])[..2].try_into().unwrap()),
        [(2, a), (2, b), ..] => Hand::TwoPair { high: a, low: b, kicker: kicker(&[a, b])[0] },
        [(2, a), ..] => Hand::Pair { pair: a, kickers: std::array::from_fn(|i| kicker(&[a])[i]) },
        _ => Hand::HighCard(kicker(&[])[..5].try_into().expect("five ranks")),
    }
}

#[derive(Debug)]
struct Player<'n> { name: &'n str, hole: [Card; 2], bet: u32, folded: bool }

/// Splits the bets into main and side pots and pays each to its best hands.
fn showdown<'n>(players: &[Player<'n>], board: &[Card]) -> (Vec<(u32, Vec<&'n str>)>, BTreeMap<&'n str, u32>) {
    let hands: Vec<Option<Hand>> = players
        .iter()
        .map(|p| (!p.folded).then(|| best_hand(&[board, &p.hole].concat())))
        .collect();
    let mut levels: Vec<u32> = players.iter().filter(|p| !p.folded).map(|p| p.bet).collect();
    levels.sort_unstable();
    levels.dedup();
    let mut pots = Vec::new();
    let mut won: BTreeMap<&str, u32> = players.iter().map(|p| (p.name, 0)).collect();
    let mut floor = 0;
    let highest = levels.last().copied().unwrap_or(0);
    for level in levels {
        let cap = if level == highest { u32::MAX } else { level };
        let pot: u32 = players.iter().map(|p| p.bet.min(cap).saturating_sub(floor)).sum();
        let eligible = players.iter().zip(&hands).filter(|(p, h)| h.is_some() && p.bet >= level);
        let best = eligible.clone().filter_map(|(_, h)| *h).max();
        let winners: Vec<&str> = eligible.filter(|(_, h)| **h == best).map(|(p, _)| p.name).collect();
        let share = pot / winners.len() as u32;
        let mut odd = pot % winners.len() as u32;
        for w in &winners {
            *won.get_mut(w).unwrap() += share + if odd > 0 { odd -= 1; 1 } else { 0 };
        }
        pots.push((pot, winners));
        floor = level;
    }
    (pots, won)
}

fn equity(a: &[Card], b: &[Card], board: &[Card]) -> (u32, u32, u32) {
    let used: Vec<Card> = [a, b, board].concat();
    let deck: Vec<Card> = Rank::ALL
        .iter()
        .flat_map(|&rank| [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades].map(|suit| Card { rank, suit }))
        .filter(|c| !used.contains(c))
        .collect();
    let mut tally = (0, 0, 0);
    let mut run = |extra: &[Card]| {
        let full = [board, extra].concat();
        let (x, y) = (best_hand(&[a, &full[..]].concat()), best_hand(&[b, &full[..]].concat()));
        match x.cmp(&y) {
            std::cmp::Ordering::Greater => tally.0 += 1,
            std::cmp::Ordering::Equal => tally.1 += 1,
            std::cmp::Ordering::Less => tally.2 += 1,
        }
    };
    match 5 - board.len() {
        0 => run(&[]),
        1 => deck.iter().for_each(|c| run(std::slice::from_ref(c))),
        2 => {
            for (i, &c) in deck.iter().enumerate() {
                for &d in &deck[i + 1..] {
                    run(&[c, d]);
                }
            }
        }
        n => unimplemented!("{n} cards to come"),
    }
    tally
}

fn main() {
    let samples = [
        "As Ks Qs Js Ts", "5h 4h 3h 2h Ah 9c 9d", "9c 9d 9h 9s 2c 2d 2h", "Kc Kd Kh 7s 7c 2d 2h", "Kc Kd Kh 7s 7c 7d 2h",
        "2h 9h Jh 4h Kh 3h Ac", "Ac 2d 3h 4s 5c Kd Qd", "Tc Jd Qh Ks Ac 2d 2c", "8c 8d 8h 2s 5c Jd", "Qc Qd 4h 4s Ac As 9d",
        "3c 3d Kh 9s 7c", "2c 4d 6h 8s Tc Qd Ad",
    ];
    let mut hands: Vec<(Hand, &str)> = samples.iter().map(|s| (best_hand(&cards(s)), *s)).collect();
    for (h, s) in &hands {
        println!("{s:<22}{h}");
    }
    hands.sort_by(|a, b| b.cmp(a));
    println!("{:?}", hands.iter().map(|(_, s)| &s[..5]).collect::<Vec<_>>());
    println!("{:?}", hands.last().unwrap().0);
    assert!(Hand::Straight(Rank::Five) < Hand::Straight(Rank::Six) && Hand::Flush([Rank::Seven; 5]) > Hand::Straight(Rank::Ace));

    let board = cards("Kh 9h 4c 4d 2h");
    println!("board {board:?}");
    let seat = |name, hole: &str, bet, folded| {
        let c = cards(hole);
        Player { name, hole: [c[0], c[1]], bet, folded }
    };
    let tables = [
        vec![seat("ann", "Ah Qh", 50, false), seat("bob", "Ks Kd", 200, false), seat("cat", "4h 4s", 120, false), seat("dan", "As Ac", 200, true)],
        vec![seat("ann", "Kc Qs", 75, false), seat("bob", "Kd Qd", 75, false), seat("cat", "9s 8s", 30, false), seat("dan", "7c 7d", 11, true)],
        vec![seat("ann", "3c 5s", 10, false), seat("bob", "2s 7s", 40, true)],
    ];
    for t in &tables {
        for p in t.iter().filter(|p| !p.folded) {
            println!("  {} {} {}: {}", p.name, p.hole[0], p.hole[1], best_hand(&[&board[..], &p.hole[..]].concat()));
        }
        let (pots, won) = showdown(t, &board);
        println!("  pots {pots:?}\n  won {won:?}");
        assert_eq!(won.values().sum::<u32>(), t.iter().map(|p| p.bet).sum());
    }

    let (w, t, l) = equity(&cards("Ah Kh"), &cards("8c 8d"), &cards("Qh 7h 2c"));
    println!("turn and river: {w} {t} {l} -> {:.2}%", (w as f64 + t as f64 / 2.0) / (w + t + l) as f64 * 100.0);
    println!("river: {:?}", equity(&cards("Ah Kh"), &cards("8c 8d"), &cards("Qh 7h 2c 8h")));
    println!("{:?}", ["1c", "Tx", "10h", "", "td"].map(|s| s.parse::<Card>()));
    equity(&cards("Ah Kh"), &cards("8c 8d"), &cards(""));
}
