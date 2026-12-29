//! Concurrent map, arena allocation, cleanup guards and a seeded random walk.
use bumpalo::collections::Vec as BumpVec;
use bumpalo::Bump;
use dashmap::DashMap;
use scopeguard::{defer, guard, ScopeGuard};
use std::cell::Cell;
use std::thread;

struct Node<'a> {
    value: i32,
    left: Cell<Option<&'a Node<'a>>>,
    right: Cell<Option<&'a Node<'a>>>,
}
fn insert<'a>(arena: &'a Bump, root: &'a Node<'a>, value: i32) {
    let mut at = root;
    loop {
        let side = if value < at.value { &at.left } else { &at.right };
        match side.get() {
            Some(next) => at = next,
            None => {
                side.set(Some(arena.alloc(Node { value, left: Cell::new(None), right: Cell::new(None) })));
                return;
            }
        }
    }
}
fn walk<'a>(n: Option<&'a Node<'a>>, out: &mut BumpVec<'a, i32>) {
    if let Some(n) = n {
        walk(n.left.get(), out);
        out.push(n.value);
        walk(n.right.get(), out);
    }
}

fn work(fail: bool) -> Result<u32, String> {
    defer! { println!("cleaning up"); }
    let mut draft = guard(vec![1, 2, 3], |v| println!("throwing away {v:?}"));
    draft.push(4);
    if fail {
        return Err("failed".into());
    }
    Ok(ScopeGuard::into_inner(draft).iter().sum())
}

fn main() {
    let arena = Bump::new();
    let root = arena.alloc(Node { value: 50, left: Cell::new(None), right: Cell::new(None) });
    let mut rng = fastrand::Rng::with_seed(7);
    for v in [30, 70, 20, 60, 90, 35] {
        insert(&arena, root, v);
    }
    let mut out = BumpVec::new_in(&arena);
    walk(Some(root), &mut out);
    println!("{out:?} {}", arena.alloc_str("in the arena"));
    println!("{}", bumpalo::format!(in &arena, "{}-{}", 1, "x"));

    println!("{:?}", work(false));
    println!("{:?}", work(true));

    let words = DashMap::new();
    thread::scope(|s| {
        for chunk in ["a b a", "b c", "a"] {
            let words = &words;
            s.spawn(move || {
                for w in chunk.split(' ') {
                    *words.entry(w).or_insert(0) += 1;
                }
            });
        }
    });
    let mut list: Vec<_> = words.iter().map(|e| (*e.key(), *e.value())).collect();
    list.sort();
    println!("{list:?} {}", words.contains_key("z"));
    println!("{:?} {:?}", words.remove("c"), words.get("a").map(|v| *v));
    words.alter("a", |_, n| n * 10);
    words.retain(|_, n| *n > 5);
    println!("{words:?}");

    let mut dice: Vec<u8> = (0..5).map(|_| rng.u8(1..=6)).collect();
    rng.shuffle(&mut dice);
    println!("{} {}", dice.iter().all(|d| (1..=6).contains(d)), rng.usize(..10) < 10);
    let (a, b) = (fastrand::Rng::with_seed(1).u32(..), fastrand::Rng::with_seed(1).u32(..));
    println!("{}", a == b);
}
