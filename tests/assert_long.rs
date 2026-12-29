// exit: 101
use std::panic::catch_unwind as cu; #[derive(Debug, PartialEq, Clone)] struct Config { name: String, limit: usize, nested: Option<Box<Config>> } fn config(name: &str, limit: usize) -> Config { Config { name: name.to_string(), limit, nested: None } } fn check_everything_about(a: &Config, b: usize, c: &str) -> bool { false }
fn main() { let first = config("first", 10); let second = config("second", 20); let numbers = vec![1u64, 2, 3];
    let _ = cu(|| assert!(first.name == "a rather long name that goes on" && second.name == "another long name" && first.limit > second.limit));
    let _ = cu(|| assert!(check_everything_about(&first, second.limit + first.limit, "some text that is long enough to break")));
    let _ = cu(|| assert!(numbers.iter().map(|n| n * 1000).filter(|n| n % 7 == 0).all(|n| n > 5_000 && n < 10_000) || numbers.iter().any(|n| *n > 1000)));
    let _ = cu(|| assert!(first == Config { name: "somebody else entirely".to_string(), limit: 12345678, nested: Some(Box::new(config("inner", 1))) }));
    let _ = cu(|| assert!(matches!(first.nested.as_ref().map(|c| (c.name.as_str(), c.limit)), Some(("some name", 1 | 2 | 3)) | Some(("other name", 4..=9)))));
    let _ = cu(|| assert!(numbers.iter().fold(0, |sum, n| { let twice = n * 2; if twice > 4 { sum } else { sum + twice } }) == numbers.iter().copied().sum::<u64>() * 2));
    let _ = cu(|| assert!(match numbers.get(1) { Some(2) => first.limit == second.limit, Some(n) if *n > 100_000_000 => true, _ => false }));
    assert!([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24].contains(&100)); }
