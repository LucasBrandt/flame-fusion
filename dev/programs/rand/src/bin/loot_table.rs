//! Weighted drops for a game, driven by a fixed seed.
use rand::distr::weighted::{Error as WeightError, WeightedIndex};
use rand::distr::{Bernoulli, Distribution, Uniform};
use rand::prelude::*;
use rand_chacha::ChaCha8Rng;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rarity {
    Common,
    Uncommon,
    Rare,
    Legendary,
}

const TABLE: [(Rarity, u32); 4] =
    [(Rarity::Common, 70), (Rarity::Uncommon, 22), (Rarity::Rare, 7), (Rarity::Legendary, 1)];

#[derive(Debug)]
struct Item {
    rarity: Rarity,
    level: u8,
    power: f32,
    cursed: bool,
}

/// A distribution over whole items, so `rng.sample(&ItemDistr{..})` works.
struct ItemDistr {
    rarity: WeightedIndex<u32>,
    level: Uniform<u8>,
    cursed: Bernoulli,
}

impl ItemDistr {
    fn new(max_level: u8) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(ItemDistr {
            rarity: WeightedIndex::new(TABLE.iter().map(|t| t.1))?,
            level: Uniform::new_inclusive(1, max_level)?,
            cursed: Bernoulli::from_ratio(1, 8)?,
        })
    }
}

impl Distribution<Item> for ItemDistr {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Item {
        let rarity = TABLE[self.rarity.sample(rng)].0;
        let level = self.level.sample(rng);
        let base = 10.0 * (1 + rarity as u8) as f32;
        Item { rarity, level, power: base + rng.random_range(0.0..level as f32), cursed: self.cursed.sample(rng) }
    }
}

fn main() {
    let mut rng = ChaCha8Rng::seed_from_u64(2024);
    let distr = ItemDistr::new(60).unwrap();
    for item in distr.sample_iter(&mut rng).take(8) {
        println!("{:<10} lvl {:>2} power {:>6.2}{}", format!("{:?}", item.rarity), item.level, item.power,
            if item.cursed { " (cursed)" } else { "" });
    }

    let distr = ItemDistr::new(10).unwrap();
    let mut seen: BTreeMap<Rarity, u32> = BTreeMap::new();
    for item in (&distr).sample_iter(&mut rng).take(5_000) {
        *seen.entry(item.rarity).or_insert(0) += 1;
    }
    println!("5000 drops: {seen:?}");

    // Pity timer: raise legendary odds after each miss.
    let mut weights = WeightedIndex::new([99u32, 1]).unwrap();
    let mut pulls = 0;
    loop {
        pulls += 1;
        if weights.sample(&mut rng) == 1 {
            break;
        }
        let current = weights.weight(1).unwrap();
        weights.update_weights(&[(1, &(current * 2))]).unwrap();
    }
    println!("legendary after {pulls} pulls, final weights {:?} / {}", weights.weights().collect::<Vec<_>>(), weights.total_weight());

    println!("choose_weighted: {:?}", TABLE.choose_weighted(&mut rng, |t| t.1).map(|t| t.0));
    let two: Vec<_> = TABLE.sample_weighted(&mut rng, 2, |t| t.1 as f64).unwrap().map(|t| t.0).collect();
    println!("two distinct tiers: {two:?}");

    println!("-- errors");
    let errors: [Result<WeightedIndex<i32>, WeightError>; 3] =
        [WeightedIndex::new(Vec::<i32>::new()), WeightedIndex::new([0, 0]), WeightedIndex::new([3, -1])];
    for e in errors {
        let e = e.unwrap_err();
        println!("{e:?}: {e}");
    }
    let empty: [(u8, u32); 0] = [];
    println!("{:?}", empty.choose_weighted(&mut rng, |t| t.1));
    println!("{}", Uniform::new(5, 5).unwrap_err());
    println!("{}", Uniform::new(0.0, f64::NAN).unwrap_err());
    println!("{}", Bernoulli::new(1.5).unwrap_err());
    if let Err(e) = ItemDistr::new(0) {
        eprintln!("bad item table: {e}");
        std::process::exit(3);
    }
}
