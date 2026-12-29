//! Group a flat list of sales records into a per-region report.
use itertools::{Itertools, MinMaxResult};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
struct Sale {
    region: &'static str,
    product: &'static str,
    units: u32,
    cents: u64,
}

fn sales() -> Vec<Sale> {
    let s = |region, product, units, cents| Sale { region, product, units, cents };
    vec![
        s("north", "widget", 10, 2_500),
        s("north", "gadget", 3, 9_900),
        s("south", "widget", 7, 2_450),
        s("south", "doohickey", 1, 120_000),
        s("south", "gadget", 12, 9_500),
        s("east", "widget", 4, 2_600),
        s("north", "widget", 2, 2_500),
        s("east", "gizmo", 40, 199),
    ]
}

fn main() {
    let data = sales();

    println!("== runs of consecutive regions ==");
    for (region, group) in &data.iter().chunk_by(|s| s.region) {
        let (units, products): (Vec<u32>, Vec<&str>) =
            group.map(|s| (s.units, s.product)).unzip();
        println!("{region:<6} units={units:?} products={}", products.iter().join("+"));
    }

    println!("== totals per region ==");
    let sorted = data.iter().sorted_by_key(|s| (s.region, std::cmp::Reverse(s.units)));
    for (region, group) in &sorted.chunk_by(|s| s.region) {
        let rows = group.collect_vec();
        let total: u64 = rows.iter().map(|s| s.units as u64 * s.cents).sum();
        println!("{region:<6} ${:>8.2} over {} rows", total as f64 / 100.0, rows.len());
        for row in rows {
            println!("    {:>3} x {:<10} @ {:>6}", row.units, row.product, row.cents);
        }
    }

    println!("== into_group_map ==");
    let by_product: BTreeMap<_, _> = data
        .iter()
        .map(|s| (s.product, s.units))
        .into_group_map()
        .into_iter()
        .collect();
    println!("{by_product:?}");
    let by_size: BTreeMap<bool, Vec<Sale>> =
        data.iter().cloned().into_group_map_by(|s| s.units >= 10).into_iter().collect();
    for (big, rows) in &by_size {
        println!("big={big}: {}", rows.iter().map(|r| format!("{}/{}", r.region, r.product)).join(", "));
    }

    println!("== grouping map aggregates ==");
    let sums = data.iter().map(|s| (s.region, s.units)).into_grouping_map().sum();
    println!("sum  {:?}", sums.into_iter().sorted().collect_vec());
    let maxes = data.iter().into_grouping_map_by(|s| s.region).max_by_key(|_, s| s.cents);
    for (k, v) in maxes.into_iter().sorted_by_key(|(k, _)| *k) {
        println!("max  {k}: {v:?}");
    }
    let folded = data
        .iter()
        .into_grouping_map_by(|s| s.product)
        .fold(String::new(), |acc, _k, s| acc + &s.region[..1]);
    println!("fold {:?}", folded.into_iter().sorted().collect_vec());

    println!("== counts ==");
    let counts = data.iter().counts_by(|s| s.product);
    for (product, n) in counts.iter().sorted_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0))) {
        println!("{product:<10} {}", "#".repeat(*n));
    }

    match data.iter().minmax_by_key(|s| s.units as u64 * s.cents) {
        MinMaxResult::NoElements => println!("no sales"),
        MinMaxResult::OneElement(s) => println!("only {s:?}"),
        MinMaxResult::MinMax(lo, hi) => println!("smallest {lo:?}\nlargest  {hi:?}"),
    }
}
