//! Inline versus spilled storage, and the Vec-like editing methods.
use smallvec::{smallvec, SmallVec};

type Args<'a> = SmallVec<&'a str, 3>;

#[derive(Debug)]
struct Command<'a> {
    name: &'a str,
    args: Args<'a>,
}

fn parse(line: &str) -> Option<Command<'_>> {
    let mut words = line.split_whitespace();
    Some(Command { name: words.next()?, args: words.collect() })
}

fn report<T: std::fmt::Debug, const N: usize>(label: &str, v: &SmallVec<T, N>) {
    println!("{label:<16} len={} spilled={} {v:?}", v.len(), v.spilled());
}

fn main() {
    for line in ["ls", "cp a b", "tar c f out.tar src", ""] {
        match parse(line) {
            Some(c) => println!("{:<4} {} args, on heap: {}, {:?}", c.name, c.args.len(), c.args.spilled(), c),
            None => println!("(blank)"),
        }
    }

    println!("-- growth");
    let mut v: SmallVec<u32, 4> = SmallVec::new();
    println!("inline_size={} cap={}", SmallVec::<u32, 4>::inline_size(), v.capacity());
    for i in 0..6 {
        v.push(i * i);
        println!("push {:>2}: len={} spilled={} roomy={}", i * i, v.len(), v.spilled(), v.capacity() >= v.len());
    }
    v.truncate(3);
    report("truncated", &v);
    v.shrink_to_fit();
    report("shrunk", &v);

    println!("-- editing");
    v.insert(1, 100);
    v.insert(0, 7);
    report("insert", &v);
    println!("remove(2)={} swap_remove(0)={} pop={:?}", v.remove(2), v.swap_remove(0), v.pop());
    report("after", &v);
    v.extend_from_slice(&[5, 5, 6, 6, 6, 7]);
    v.extend([8, 9]);
    report("extended", &v);
    v.dedup();
    report("dedup", &v);
    v.retain(|x| x % 2 == 1);
    report("retain odd", &v);
    v.resize(6, 42);
    report("resize", &v);
    let drained: Vec<u32> = v.drain(1..4).collect();
    println!("drained {drained:?}, left {v:?}");
    let replaced: SmallVec<u32, 2> = v.splice(..1, [1, 2, 3]).collect();
    println!("splice out {replaced:?}, now {v:?}");
    let evens: Vec<_> = v.extract_if(.., |x| *x % 2 == 0).collect();
    println!("extracted {evens:?}, now {v:?}");
    println!("pop_if {:?} {:?}", v.pop_if(|x| *x > 100), v.pop_if(|x| *x == 3));

    println!("-- constructors");
    let a: SmallVec<i64, 8> = smallvec![1, 2, 3];
    let b: SmallVec<i64, 2> = smallvec![-1; 5];
    let c = SmallVec::<u8, 16>::from_slice_copy(b"bytes");
    let d: SmallVec<String, 2> = SmallVec::from(vec!["x".to_string(), "y".to_string()]);
    let e: SmallVec<char, 4> = "héllo".chars().rev().collect();
    const F: SmallVec<u8, 4> = SmallVec::inline([9, 8]);
    report("macro list", &a);
    report("macro repeat", &b);
    report("slice", &c);
    println!("from vec {d:?}");
    report("collect", &e);
    report("const", &F);

    println!("-- as slices");
    println!("{:?} {:?} {:?}", a.first(), a.iter().rev().collect::<Vec<_>>(), &a[1..]);
    println!("{} {:?} {}", a.contains(&2), b.binary_search(&0), c.is_ascii());
    let mut sorted = e.clone();
    sorted.sort_unstable();
    println!("{sorted:?} {}", sorted.iter().collect::<String>());
    println!("{} {} {}", a == [1, 2, 3], a < SmallVec::<i64, 2>::from([1, 3]), a == SmallVec::<i64, 1>::from([1, 2, 3]));
    println!("{:?} {:?}", d.join("+"), a.iter().zip(&b).map(|(x, y)| x * y).sum::<i64>());
    println!("into_vec {:?} into_inner {:?}", a.into_vec(), SmallVec::<u8, 2>::from([1, 2]).into_inner());
    println!("into_inner, wrong length: {:?}", SmallVec::<u8, 3>::from([1, 2]).into_inner());
    println!("boxed {:?}", e.into_boxed_slice());
}
