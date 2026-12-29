// References to the values of a map with very many keys, in a program that looks at memory.
use std::collections::{BTreeMap, HashMap};

fn address(x: &u32) -> usize {
    x as *const u32 as usize
}

fn main() {
    let mut grid: HashMap<(u32, u32), u32> = HashMap::new();
    for i in 0..80_000u32 {
        *grid.entry((i % 40_000, i / 80_000)).or_default() += i % 3 + 1;
    }
    println!("{} {}", grid.len(), grid.values().map(|&n| n as u64).sum::<u64>());

    let mut names: BTreeMap<String, u32> = BTreeMap::new();
    for word in ["a", "b", "a", "c", "b", "a"] {
        let n = names.entry(word.to_string()).or_insert(0);
        let p = n as *mut u32;
        unsafe { *p += 1 };
        *n *= 2;
    }
    println!("{names:?}");
    println!("{} {}", address(&names["a"]) == address(&names["a"]), address(&names["a"]) == address(&names["b"]));
    let copy = names.clone();
    *names.get_mut("a").unwrap() += 100;
    println!("{} {} {}", names["a"], copy["a"], address(&names["a"]) == address(&copy["a"]));

    // Taken out and put back: another value.
    let was = names.remove("a");
    *names.entry("a".to_string()).or_insert(5) += 1;
    let p = names.get_mut("a").unwrap() as *mut u32;
    println!("{was:?} {}", unsafe { *p });
}
