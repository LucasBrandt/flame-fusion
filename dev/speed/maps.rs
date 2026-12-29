// Hash maps, sorted maps and sets, with numbers, strings and tuples as keys.
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

fn main() {
    let text = "the quick brown fox jumps over the lazy dog and the dog sleeps while the fox runs ".repeat(2500);
    let mut words: HashMap<&str, usize> = HashMap::new();
    for w in text.split_whitespace() {
        *words.entry(w).or_insert(0) += 1;
    }
    let mut sorted: Vec<_> = words.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    println!("{:?}", &sorted[..4]);

    let mut squares: HashMap<u64, u64> = HashMap::new();
    for i in 0..200_000u64 {
        *squares.entry(i * i % 10_007).or_default() += i;
    }
    println!("{} {:?}", squares.len(), squares.get(&4));

    let mut owned: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    for i in 0..60_000u32 {
        owned.entry(format!("k{}", i % 97)).or_default().push(i);
    }
    println!("{} {:?}", owned.len(), owned.iter().next().map(|(k, v)| (k, v.len())));
    println!("{}", owned.range("k3".to_string().."k5".to_string()).map(|(_, v)| v.iter().sum::<u32>()).sum::<u32>());

    // The shortest way through a maze.
    let wall = |x: i32, y: i32| (x * x + 3 * x + 2 * x * y + y + y * y + 1364).count_ones() % 2 == 1;
    let (mut seen, mut queue) = (HashSet::from([(1, 1)]), VecDeque::from([((1, 1), 0)]));
    let mut far = 0;
    while let Some(((x, y), d)) = queue.pop_front() {
        far = far.max(d);
        for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let next = (x + dx, y + dy);
            if next.0 >= 0 && next.1 >= 0 && next.0 < 200 && next.1 < 200 && !wall(next.0, next.1) && seen.insert(next) {
                queue.push_back((next, d + 1));
            }
        }
    }
    println!("{} {far}", seen.len());
}
