// Types that only become known after the code that depends on them.
fn main() {
    let mut words = Vec::new();
    for w in ["a", "b", "c"] {
        let so_far = if words.is_empty() { String::from("-") } else { words.join("+") };
        println!("{}", so_far);
        words.push(w.to_string());
    }
    let mut rows = vec![];
    let shape = |r: &Vec<Vec<i32>>| r.concat().len();
    rows.push(vec![1, 2]);
    rows.push(vec![3]);
    println!("{:?} {:?} {}", rows.concat(), rows.join(&0), shape(&rows));
    let mut best = None;
    for n in [3, 9, 4] {
        if best.map_or(true, |b| n > b) {
            best = Some(n);
        }
    }
    println!("{:?}", best);
    let mut table = std::collections::HashMap::new();
    table.entry("x").or_insert_with(Vec::new).push(1.5);
    println!("{:?} {}", table["x"], table.len());
    let parsed: Result<Vec<u8>, _> = "1,2,300".split(',').map(|s| s.parse()).collect();
    println!("{}", parsed.is_err());
    let mut acc: u64 = Default::default();
    for x in [1u64, 2, 3] {
        acc += x;
    }
    println!("{}", acc);
}
