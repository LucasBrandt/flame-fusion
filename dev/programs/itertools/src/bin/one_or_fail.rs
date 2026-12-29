//! Cardinality checks, fallible iteration and extrema; ends by failing a lookup.
#![allow(deprecated)]
use itertools::{Either, FoldWhile, Itertools, MinMaxResult};
use std::error::Error;
use std::num::ParseIntError;

#[derive(Debug, Clone, Copy)]
struct User {
    id: u32,
    name: &'static str,
    admin: bool,
}

const USERS: &[User] = &[
    User { id: 1, name: "root", admin: true },
    User { id: 2, name: "maria", admin: false },
    User { id: 3, name: "li", admin: true },
    User { id: 4, name: "maria", admin: false },
];

fn find_by_name(name: &str) -> Result<User, String> {
    USERS
        .iter()
        .copied()
        .filter(|u| u.name == name)
        .exactly_one()
        .map_err(|e| {
            let text = e.to_string();
            format!("lookup {name:?}: {text}; candidates {:?}", e.map(|u| u.id).collect_vec())
        })
}

fn sum_all(input: &str) -> Result<i64, ParseIntError> {
    input.split(',').map(|s| s.trim().parse::<i64>()).process_results(|it| it.sum())
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("{:?}", find_by_name("li"));
    println!("{:?}", find_by_name("nobody"));
    println!("{:?}", find_by_name("maria"));
    println!("at_most_one: {:?}", USERS.iter().filter(|u| u.id > 9).at_most_one().map_err(|e| e.to_string()));
    println!("debug: {:?}", (1..4).exactly_one().unwrap_err());

    println!("sum {:?} / {:?}", sum_all("1, 2,39"), sum_all("1,x,3"));
    let parsed: Result<Vec<u8>, _> = "10 20 300".split(' ').map(str::parse::<u8>).try_collect();
    println!("try_collect: {}", parsed.unwrap_err());
    let (good, bad): (Vec<i32>, Vec<String>) =
        ["4", "five", "6", ""].iter().partition_map(|s| match s.parse::<i32>() {
            Ok(n) => Either::Left(n),
            Err(e) => Either::Right(format!("{s:?}: {e}")),
        });
    println!("good={good:?}\nbad={bad:#?}");
    println!("fold_ok: {:?}", ["2", "3", "7"].iter().map(|s| s.parse::<u32>()).fold_ok(1, |a, b| a * b));

    let overflowed = (1..).fold_while(1u32, |acc, x| match acc.checked_mul(x) {
        Some(n) => FoldWhile::Continue(n),
        None => FoldWhile::Done(acc),
    });
    println!("largest factorial in u32: {:?} -> {}", overflowed, overflowed.into_inner());

    let temps = [3.5f64, -1.25, 18.0, 7.75, 18.0, -1.25];
    println!("max at {:?}, min at {:?}",
        temps.iter().position_max_by(|a, b| a.total_cmp(b)),
        temps.iter().position_min_by(|a, b| a.total_cmp(b)));
    println!("max set: {:?}", USERS.iter().max_set_by_key(|u| u.name.len()).iter().map(|u| u.id).collect_vec());
    println!("minmax: {:?} {:?} {:?}", [5, 1, 9].iter().minmax(), [5].iter().minmax(), Vec::<i32>::new().iter().minmax());
    if let MinMaxResult::MinMax(a, b) = USERS.iter().position_minmax_by_key(|u| u.name) {
        println!("alphabetical first/last: {} {}", USERS[a].name, USERS[b].name);
    }
    println!("smallest: {:?} largest: {:?}",
        [9, 2, 7, 4].into_iter().k_smallest(2).collect_vec(),
        [9, 2, 7, 4].into_iter().k_largest(2).collect_vec());
    println!("tail: {:?}", (1..=10).tail(3).collect_vec());
    println!("tuple: {:?} {:?}", "a=b".split('=').collect_tuple::<(_, _)>(), "a=b=c".split('=').collect_tuple::<(_, _)>());
    println!("tree: {:?}", (1..=7).map(|n| n.to_string()).tree_reduce(|a, b| format!("({a} {b})")));
    println!("all_equal_value: {:?}", [1, 1, 2].iter().all_equal_value());

    let admin = USERS.iter().filter(|u| u.admin).map(|u| u.name).exactly_one()?;
    println!("unreachable: the only admin is {admin}");
    Ok(())
}
