// The places where Ruby and Rust quietly disagree.
use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
struct P {
    x: f64,
    y: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Key {
    Id(u32),
    Name(String),
    Pair { a: i8, b: (i8, char) },
}

fn swap_em<T>(a: &mut T, b: &mut T) {
    std::mem::swap(a, b);
}

fn inc_all(v: &mut [i32]) {
    for x in v.iter_mut() {
        *x += 1;
    }
}

fn first_big(rows: &Vec<Vec<i32>>) -> Option<(usize, usize)> {
    let mut found = None;
    'outer: for (i, row) in rows.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            if *v < 0 {
                continue 'outer;
            }
            if *v > 10 {
                found = Some((i, j));
                break 'outer;
            }
        }
        if i > 100 {
            break;
        }
    }
    found
}

fn largest<T: PartialOrd + Copy>(xs: &[T]) -> T {
    let mut m = xs[0];
    for &x in xs {
        if x > m {
            m = x;
        }
    }
    m
}

fn classify(n: i32) -> &'static str {
    match n {
        i32::MIN..=-1 => "negative",
        0 => "zero",
        x if x % 2 == 0 => "even",
        1 | 3 | 5 | 7 | 9 => "small odd",
        _ => "odd",
    }
}

fn main() {
    // truncating division
    println!("{} {} {} {}", -7 / 2, -7 % 2, (-7i32).rem_euclid(2), 7 / -2);
    // wrapping, checked, saturating
    let x: u8 = 250;
    println!(
        "{} {:?} {:?} {}",
        x.wrapping_add(10),
        x.checked_add(10),
        x.checked_sub(1),
        x.saturating_add(10)
    );
    println!(
        "{} {} {} {}",
        300i32 as u8, -1i32 as u32, 3.99f64 as i32, -5i64 as usize
    );
    println!("{} {} {}", u64::MAX, i64::MIN, 'a' as u8 + 1);
    println!("{} {}", !0u8, !5i32);
    // hashing with wrapping_mul
    let mut h: u64 = 0xcbf29ce484222325;
    for b in "ruby".bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    println!("{:016x} {:#b} {:#x}", h, 5, 255);
    // Copy semantics
    let a = P { x: 1.0, y: 2.0 };
    let mut b = a;
    b.x = 9.0;
    println!("{:?} {:?} {}", a, b, a < b);
    let arr = [1, 2, 3];
    let mut arr2 = arr;
    arr2[0] = 100;
    println!("{:?} {:?}", arr, arr2);
    let mut grid = [[0; 3]; 2];
    grid[1][2] = 7;
    println!("{:?}", grid);
    let mut nested = vec![vec!['.'; 3]; 2];
    nested[0][1] = '#';
    println!(
        "{}",
        nested
            .iter()
            .map(|r| r.iter().collect::<String>())
            .collect::<Vec<_>>()
            .join("/")
    );
    // shadowing
    let v = 5;
    {
        let v = v * 2;
        println!("{}", v);
    }
    let add = |k| k + v;
    let v = "shadow";
    println!("{} {}", v, add(1));
    // swaps through &mut
    let (mut p, mut q) = (1, 2);
    swap_em(&mut p, &mut q);
    let (mut s, mut t) = (String::from("s"), String::from("t"));
    swap_em(&mut s, &mut t);
    println!("{} {} {} {}", p, q, s, t);
    let mut nums = vec![3, 1, 2];
    inc_all(&mut nums);
    nums.sort();
    println!("{:?} {:?}", nums, first_big(&vec![vec![-1, 50], vec![1, 2, 30]]));
    println!(
        "{} {} {}",
        largest(&[1, 5, 3]),
        largest(&[1.5, 0.2]),
        largest(&['x', 'b'])
    );
    for n in [-4, 0, 12, 7, 13] {
        print!("{} ", classify(n));
    }
    println!();
    // collections
    let mut m: BTreeMap<Key, Vec<i32>> = BTreeMap::new();
    m.entry(Key::Name("z".into())).or_default().push(1);
    m.entry(Key::Id(7)).or_default().push(2);
    m.entry(Key::Id(7)).or_default().push(3);
    m.insert(Key::Pair { a: 1, b: (2, 'q') }, vec![]);
    println!("{:?}", m);
    for (k, v) in &mut m {
        v.push(0);
        if let Key::Id(n) = k {
            println!("id {} {:?}", n, v);
        }
    }
    let words = "the cat the dog the end";
    let mut freq: HashMap<&str, i32> = HashMap::new();
    for w in words.split_whitespace() {
        *freq.entry(w).or_insert(0) += 1;
    }
    let mut pairs: Vec<(&str, i32)> = freq.into_iter().collect();
    pairs.sort_by_key(|&(w, n)| (Reverse(n), w));
    println!("{:?}", pairs);
    let set: HashSet<i32> = [1, 2, 3].into_iter().collect();
    let other: HashSet<i32> = HashSet::from([2, 3, 4]);
    let both: BTreeSet<_> = set.intersection(&other).cloned().collect();
    println!("{:?} {}", both, set.contains(&9));
    let mut dq: VecDeque<i32> = VecDeque::new();
    dq.push_back(1);
    dq.push_front(0);
    println!("{:?} {:?} {:?}", dq.pop_front(), dq, dq.len());
    let mut heap = BinaryHeap::new();
    for n in [5, 1, 8, 3] {
        heap.push(Reverse(n));
    }
    while let Some(Reverse(n)) = heap.pop() {
        print!("{} ", n);
    }
    println!();
    // floats
    println!("{} {:?} {} {:?} {}", 1.0, 1.0, 1e21, 1e16, 0.1 + 0.2);
    println!("{} {:?} {:.0} {:.1} {}", 1e-7, 1e-7, 2.5, 0.25, f64::NAN);
    println!("{:?}", P::default());
    println!(
        "{:?} {:?}",
        1.0f64.partial_cmp(&f64::NAN),
        2.cmp(&1) == Ordering::Greater
    );
    println!(
        "[{:>8}] [{:<8}] [{:^8}] [{:*^9}] [{:+}] [{:08.3}]",
        "ab", 12, 'c', "mid", 5, -3.14159
    );
    let width = 6;
    println!("[{:>width$}] [{:>1$}] [{:.*}]", 42, 5, 2, 1.23456);
    println!("{:?} {:?} {:?}", "tab\t\"q\" it's", '\'', '\n');
    println!("{:#?}", (1, vec![Some("a"), None], P { x: 0.5, y: -0.0 }));
    // iterators
    let v: Vec<i32> = (1..20).step_by(3).filter(|n| n % 2 == 1).rev().collect();
    println!("{:?} {}", v, v.iter().sum::<i32>());
    let (ev, od): (Vec<i32>, Vec<i32>) = (1..8).partition(|n| n % 2 == 0);
    println!("{:?} {:?}", ev, od);
    println!("{:?}", "héllo".char_indices().skip(1).take(2).collect::<Vec<_>>());
    println!("{:?} {}", "a=b=c".split_once('='), "héllo".len());
    println!(
        "{:?}",
        ["1", "2", "x"]
            .iter()
            .map(|s| s.parse::<i32>())
            .collect::<Result<Vec<_>, _>>()
            .is_err()
    );
    println!("{:?}", vec![1, 5, 2].iter().max_by(|a, b| a.cmp(b)));
    println!(
        "{:?}",
        [3, 1, 2].windows(2).map(|w| w[0] - w[1]).collect::<Vec<i32>>()
    );
    println!(
        "{:?}",
        vec!["x", "y"]
            .iter()
            .zip(1..)
            .map(|(a, b)| format!("{a}{b}"))
            .collect::<Vec<_>>()
    );
    let mut it = [1, 2, 3, 10, 11].iter().peekable();
    let mut runs = vec![];
    while let Some(&start) = it.next() {
        let mut end = start;
        while let Some(&&n) = it.peek() {
            if n != end + 1 {
                break;
            }
            end = n;
            it.next();
        }
        runs.push((start, end));
    }
    println!("{:?}", runs);
    let label = loop {
        if p > 100 {
            break p;
        }
        p *= 3;
    };
    println!("{}", label);
}
