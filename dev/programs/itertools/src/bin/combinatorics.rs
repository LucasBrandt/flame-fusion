//! Combinations, permutations and products: seating, dice and a tiny knapsack.
use itertools::{iproduct, Itertools};

const ITEMS: [(&str, u32, u32); 5] =
    [("tent", 7, 9), ("stove", 3, 5), ("rope", 2, 3), ("lamp", 1, 2), ("book", 2, 1)];

fn knapsack(limit: u32) -> Option<(u32, u32, Vec<&'static str>)> {
    ITEMS
        .iter()
        .powerset()
        .map(|set| {
            let weight = set.iter().map(|i| i.1).sum::<u32>();
            let value = set.iter().map(|i| i.2).sum::<u32>();
            (value, weight, set.iter().map(|i| i.0).collect_vec())
        })
        .filter(|(_, weight, _)| *weight <= limit)
        .max_by_key(|(value, weight, _)| (*value, std::cmp::Reverse(*weight)))
}

fn send_more_money() -> Option<(u32, u32, u32)> {
    // S E N D + M O R E = M O N E Y, with M fixed to 1.
    let number = |ds: &[u32]| ds.iter().fold(0, |acc, d| acc * 10 + d);
    (0..10u32).filter(|d| *d != 1).permutations(7).find_map(|p| {
        let [s, e, n, d, o, r, y] = p[..] else { return None };
        if s == 0 {
            return None;
        }
        let send = number(&[s, e, n, d]);
        let more = number(&[1, o, r, e]);
        let money = number(&[1, o, n, e, y]);
        (send + more == money).then_some((send, more, money))
    })
}

fn main() {
    println!("pairs of guests:");
    let guests = ["ann", "bob", "cid", "dee"];
    for (i, pair) in guests.iter().combinations(2).enumerate() {
        println!("  {i}: {}", pair.iter().join(" & "));
    }
    println!("triples as arrays: {:?}", guests.iter().array_combinations::<3>().collect_vec());

    println!("orderings of abc:");
    println!("  {}", "abc".chars().permutations(3).map(|p| p.into_iter().collect::<String>()).join(" "));
    println!("  2-permutations of 1..=4: {}", (1..=4).permutations(2).count());

    println!("coin multisets of size 2: {:?}", [1, 5, 10].iter().combinations_with_replacement(2).collect_vec());

    println!("dice sums:");
    let sums = (1..=6).cartesian_product(1..=6).map(|(a, b)| a + b).counts();
    for (sum, n) in sums.into_iter().sorted() {
        println!("  {sum:>2} {:<6} {:.4}", "*".repeat(n), n as f64 / 36.0);
    }

    println!("cells:");
    for (row, col, layer) in iproduct!(0..2, ['x', 'y'], [true, false]) {
        print!(" {row}{col}{}", if layer { '+' } else { '-' });
    }
    println!();

    let menu = vec![vec!["soup", "salad"], vec!["fish", "pasta", "steak"], vec!["cake"]];
    for meal in menu.iter().map(|c| c.iter()).multi_cartesian_product() {
        println!("  menu: {}", meal.iter().format(" -> "));
    }

    println!("powerset sizes: {:?}", (0..5).map(|n| (0..n).powerset().count()).collect_vec());
    for limit in [0, 3, 6, 10, 15] {
        println!("knapsack({limit:>2}) = {:?}", knapsack(limit));
    }
    println!("send+more=money: {:?}", send_more_money());

    println!("edge cases: {} {} {}",
        (0..3).combinations(0).count(),
        (0..3).combinations(4).count(),
        (0..0).permutations(0).count());
    println!("size_hint: {:?}", (0..10).combinations(3).size_hint());
}
