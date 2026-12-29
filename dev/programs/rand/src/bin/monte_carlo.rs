//! Monte Carlo estimates with independent ChaCha streams per worker.
use rand::distr::{Open01, StandardUniform, Uniform};
use rand::{Rng, RngExt, SeedableRng};
use rand_chacha::{ChaCha12Rng, ChaCha20Rng, ChaCha8Rng};

fn estimate_pi<R: Rng>(rng: &mut R, n: u32) -> f64 {
    let hits = (0..n)
        .filter(|_| {
            let (x, y): (f64, f64) = rng.random();
            x * x + y * y <= 1.0
        })
        .count();
    4.0 * hits as f64 / n as f64
}

/// Two normal variates by Marsaglia's polar method.
fn normal_pair(rng: &mut impl Rng) -> (f64, f64) {
    loop {
        let u = rng.random_range(-1.0..1.0);
        let v = rng.random_range(-1.0..1.0f64);
        let s = u * u + v * v;
        if s > 0.0 && s < 1.0 {
            let k = (-2.0 * s.ln() / s).sqrt();
            return (u * k, v * k);
        }
    }
}

fn stats(xs: &[f64]) -> (f64, f64) {
    let mean = xs.iter().sum::<f64>() / xs.len() as f64;
    let var = xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (xs.len() - 1) as f64;
    (mean, var.sqrt())
}

fn gamblers_ruin(rng: &mut impl Rng, start: u32, goal: u32, p: f64) -> (bool, u32) {
    let (mut money, mut steps) = (start, 0);
    while money > 0 && money < goal {
        steps += 1;
        if rng.random_bool(p) { money += 1 } else { money -= 1 }
    }
    (money == goal, steps)
}

fn main() {
    println!("pi with each generator, seed 7:");
    println!("  chacha8  {:.5}", estimate_pi(&mut ChaCha8Rng::seed_from_u64(7), 50_000));
    println!("  chacha12 {:.5}", estimate_pi(&mut ChaCha12Rng::seed_from_u64(7), 50_000));
    println!("  chacha20 {:.5}", estimate_pi(&mut ChaCha20Rng::seed_from_u64(7), 50_000));

    println!("streams:");
    let mut total = 0.0;
    for stream in 0..4 {
        let mut rng = ChaCha8Rng::seed_from_u64(99);
        rng.set_stream(stream);
        let pi = estimate_pi(&mut rng, 10_000);
        total += pi;
        println!("  stream {} -> {pi:.4} (word_pos {})", rng.get_stream(), rng.get_word_pos());
    }
    println!("  mean {:.4}", total / 4.0);

    let mut rng = ChaCha20Rng::from_seed([42; 32]);
    let checkpoint = rng.clone();
    let mut heights = Vec::new();
    for _ in 0..2_000 {
        let (a, b) = normal_pair(&mut rng);
        heights.extend([170.0 + 8.0 * a, 170.0 + 8.0 * b]);
    }
    let (mean, sd) = stats(&heights);
    println!("heights: n={} mean={mean:.3} sd={sd:.3}", heights.len());
    let mut bins = [0usize; 9];
    for h in &heights {
        let i = ((h - 146.0) / 6.0).floor().clamp(0.0, 8.0) as usize;
        bins[i] += 1;
    }
    for (i, n) in bins.iter().enumerate() {
        println!("  {:>3} {:<40} {n}", 146 + 6 * i, "=".repeat(n / 30));
    }

    let mut replay = checkpoint;
    println!("replay matches: {}", 170.0 + 8.0 * normal_pair(&mut replay).0 == heights[0]);

    let runs: Vec<_> = (0..500).map(|_| gamblers_ruin(&mut rng, 10, 20, 0.48)).collect();
    let wins = runs.iter().filter(|r| r.0).count();
    let longest = runs.iter().map(|r| r.1).max().unwrap();
    println!("gambler wins {wins}/500, longest game {longest} steps");

    let exp: f64 = (&mut rng).sample_iter(Open01).take(10_000).map(|u: f64| -u.ln()).sum::<f64>() / 10_000.0;
    println!("exponential mean {exp:.4}");
    let xs = (&mut rng).sample_iter(Uniform::new(0.0f64, std::f64::consts::PI).unwrap()).take(20_000);
    println!("integral of sin on 0..pi {:.4}", xs.map(f64::sin).sum::<f64>() / 20_000.0 * std::f64::consts::PI);
    let coin: Vec<bool> = rng.sample_iter(StandardUniform).take(12).collect();
    println!("{}", coin.iter().map(|&c| if c { 'H' } else { 'T' }).collect::<String>());
}
