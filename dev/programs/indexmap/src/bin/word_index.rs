//! Word statistics in first-seen order: entry API, sorting and searching.
use indexmap::map::{Entry, MutableKeys};
use indexmap::{indexmap, IndexMap};

const TEXT: &str = "It was the best of times, it was the worst of times, \
it was the age of wisdom, it was the age of foolishness";

#[derive(Debug, Default, Clone, PartialEq)]
struct Stats {
    count: usize,
    positions: Vec<usize>,
}

fn index(text: &str) -> IndexMap<String, Stats> {
    let mut map: IndexMap<String, Stats> = IndexMap::new();
    let words = text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty());
    for (pos, word) in words.enumerate() {
        let stats = map.entry(word.to_lowercase()).or_default();
        stats.count += 1;
        stats.positions.push(pos);
    }
    map
}

fn main() {
    let mut words = index(TEXT);
    println!("{} distinct words", words.len());
    for (i, (word, s)) in words.iter().enumerate() {
        println!("{i:>2} {word:<12} {} {:?}", s.count, s.positions);
    }

    println!("-- entry");
    match words.entry("best".to_string()) {
        Entry::Occupied(mut e) => {
            e.get_mut().count += 10;
            println!("occupied #{} {} -> {:?}", e.index(), e.key(), e.get());
        }
        Entry::Vacant(e) => println!("vacant {}", e.key()),
    }
    match words.entry("epoch".into()) {
        Entry::Occupied(_) => unreachable!(),
        Entry::Vacant(e) => {
            println!("vacant, would be #{}", e.index());
            e.insert(Stats { count: 1, positions: vec![99] });
        }
    }
    words.entry("age".into()).and_modify(|s| s.count = 0).or_insert_with(Stats::default);
    let n = words.entry("season".into()).or_insert_with_key(|k| Stats { count: k.len(), ..Default::default() }).count;
    println!("season {n}, age {:?}", words["age"]);
    if let Entry::Occupied(e) = words.entry("epoch".into()) {
        println!("removed {:?}", e.shift_remove_entry());
    }

    println!("-- sorting");
    words.sort_by(|k1, a, k2, b| b.count.cmp(&a.count).then_with(|| k1.cmp(k2)));
    println!("{:?}", words.iter().map(|(k, v)| format!("{k}:{}", v.count)).collect::<Vec<_>>());
    println!("first {:?}\nlast {:?}", words.first().map(|(k, _)| k), words.last());
    words.sort_keys();
    println!("{:?}", words.keys().collect::<Vec<_>>());
    println!("search of: {:?}, zebra: {:?}", words.binary_search_keys(&"of".into()), words.binary_search_keys(&"zebra".into()));
    words.sort_by_cached_key(|k, _| std::cmp::Reverse(k.len()));
    println!("{}", words.keys().cloned().collect::<Vec<_>>().join(" "));
    words.reverse();
    println!("partition point {}", words.partition_point(|k, _| k.len() < 4));

    println!("-- positions");
    println!("{:?}", words.get_full("wisdom"));
    println!("{:?} {:?}", words.get_index_of("nothing"), words.get_index(3).map(|(k, v)| (k.as_str(), v.count)));
    words.swap_indices(0, 1);
    words.move_index(2, 0);
    println!("{:?}", words.keys().take(4).collect::<Vec<_>>());
    if let Some((k, v)) = words.get_index_mut(0) {
        v.count *= 100;
        println!("{k} now {}", v.count);
    }
    words.iter_mut2().for_each(|(k, _)| k.make_ascii_uppercase());
    println!("{:?}", words.into_keys().rev().take(3).collect::<Vec<_>>());

    println!("-- totals by length");
    let mut by_len = indexmap! { 2 => 0usize, 3 => 0 };
    for w in index(TEXT).into_iter() {
        *by_len.entry(w.0.len()).or_insert(0) += w.1.count;
    }
    println!("{by_len:?}");
    println!("{by_len:#?}");
    println!("sum {} max {:?}", by_len.values().sum::<usize>(), by_len.iter().max_by_key(|(_, v)| **v));
}
