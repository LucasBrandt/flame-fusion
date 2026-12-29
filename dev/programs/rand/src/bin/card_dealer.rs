//! Shuffling, choosing and sampling from slices and iterators.
use rand::rngs::StdRng;
use rand::seq::{index, IndexedMutRandom, IndexedRandom, IteratorRandom, SliceRandom};
use rand::{RngExt, SeedableRng};
use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Card {
    rank: u8,
    suit: char,
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let r = match self.rank {
            11 => "J".into(),
            12 => "Q".into(),
            13 => "K".into(),
            14 => "A".into(),
            n => n.to_string(),
        };
        write!(f, "{r}{}", self.suit)
    }
}

fn show(cards: &[Card]) -> String {
    cards.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ")
}

fn deal(deck: &mut Vec<Card>, n: usize) -> Result<Vec<Card>, String> {
    if deck.len() < n {
        return Err(format!("cannot deal {n} cards, only {} left", deck.len()));
    }
    let mut hand = deck.split_off(deck.len() - n);
    hand.sort_by(|a, b| b.cmp(a));
    Ok(hand)
}

fn describe(hand: &[Card]) -> &'static str {
    let flush = hand.iter().all(|c| c.suit == hand[0].suit);
    let straight = hand.windows(2).all(|w| w[0].rank == w[1].rank + 1);
    let mut counts = [0; 15];
    hand.iter().for_each(|c| counts[c.rank as usize] += 1);
    counts.sort_by(|a, b| b.cmp(a));
    match (flush, straight, counts[0], counts[1]) {
        (true, true, ..) => "straight flush",
        (_, _, 4, _) => "four of a kind",
        (_, _, 3, 2) => "full house",
        (true, ..) => "flush",
        (_, true, ..) => "straight",
        (_, _, 3, _) => "three of a kind",
        (_, _, 2, 2) => "two pair",
        (_, _, 2, _) => "pair",
        _ => "high card",
    }
}

fn main() -> Result<(), String> {
    let mut rng = StdRng::seed_from_u64(0xCAFE);
    let mut deck: Vec<Card> = "♠♥♦♣".chars().flat_map(|suit| (2..=14).map(move |rank| Card { rank, suit })).collect();
    println!("one card: {}", deck.choose(&mut rng).unwrap());
    deck.shuffle(&mut rng);
    println!("top five: {}", show(&deck[47..]));

    let (picked, rest) = deck.partial_shuffle(&mut rng, 3);
    println!("partial shuffle: {} ({} others)", show(picked), rest.len());

    let players = ["ann", "bob", "cid"];
    println!("first to act: {}", players[rng.random_range(0..players.len())]);
    println!("empty choose: {:?}", <[i32]>::choose(&[], &mut rng));
    println!("two winners: {:?}", players.sample(&mut rng, 2).collect::<Vec<_>>());
    println!("as array: {:?} / {:?}", players.sample_array::<_, 2>(&mut rng), players.sample_array::<_, 4>(&mut rng));

    let mut scores = [10, 20, 30, 40];
    *scores.choose_mut(&mut rng).unwrap() += 1000;
    println!("bonus: {scores:?}");
    println!("from iterator: {:?}", (1..=1000).filter(|n| n % 7 == 0).choose(&mut rng));
    println!("stable choose: {:?}", "random".chars().choose_stable(&mut rng));
    let mut reservoir = (0..10_000u32).sample(&mut rng, 5);
    reservoir.sort();
    println!("reservoir: {reservoir:?}");
    let mut buf = [0; 6];
    println!("filled {} of {}: {buf:?}", (0..4).sample_fill(&mut rng, &mut buf), 6);
    println!("sorted buf: {:?}", { buf.sort(); buf });
    let mut lotto = index::sample(&mut rng, 49, 6).into_vec();
    lotto.sort_unstable();
    println!("lottery: {:?}", lotto.iter().map(|i| i + 1).collect::<Vec<_>>());

    for round in 1.. {
        println!("round {round}, {} cards in deck", deck.len());
        for name in players {
            let hand = deal(&mut deck, 5)?;
            println!("  {name}: {:<16} {}", show(&hand), describe(&hand));
        }
    }
    Ok(())
}
