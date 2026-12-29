//! Merge several sorted event logs and reconcile two inventories.
use itertools::{chain, izip, kmerge, merge, multizip, EitherOrBoth, Itertools};
use std::process::ExitCode;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Event {
    at: u32,
    source: &'static str,
    text: String,
}

fn log(source: &'static str, entries: &[(u32, &str)]) -> Vec<Event> {
    entries.iter().map(|&(at, t)| Event { at, source, text: t.to_owned() }).collect()
}

fn clock(at: u32) -> String {
    format!("{:02}:{:02}", at / 60, at % 60)
}

fn main() -> ExitCode {
    let web = log("web", &[(1, "GET /"), (5, "GET /login"), (62, "POST /login")]);
    let db = log("db", &[(2, "SELECT"), (5, "SELECT"), (63, "INSERT"), (64, "COMMIT")]);
    let cron = log("cron", &[(0, "tick"), (60, "tick"), (120, "tick")]);

    println!("-- timeline");
    for e in [&web, &db, &cron].into_iter().kmerge_by(|a, b| (a.at, a.source) < (b.at, b.source)) {
        println!("{} {:<5}{}", clock(e.at), e.source, e.text);
    }
    println!("kmerge: {}", kmerge([vec![1, 4, 7], vec![2, 5, 8], vec![0, 9]]).join(","));
    println!("merge:  {:?}", merge([1, 3, 5], [2, 3, 4]).collect_vec());
    println!("merge_by desc: {:?}", [9, 5, 1].iter().merge_by([8, 6, 0].iter(), |a, b| a > b).collect_vec());

    println!("-- gaps");
    let times = chain![&web, &db, &cron].map(|e| e.at).sorted().dedup().collect_vec();
    for (a, b) in times.iter().tuple_windows() {
        if b - a > 10 {
            println!("quiet from {} to {} ({}s)", clock(*a), clock(*b), b - a);
        }
    }

    println!("-- inventory");
    let expected = [("bolt", 40), ("gear", 6), ("nut", 40), ("pipe", 3)];
    let actual = [("bolt", 40), ("cog", 1), ("nut", 38), ("pipe", 3), ("wire", 9)];
    let mut problems = 0;
    for item in expected.iter().merge_join_by(actual.iter(), |a, b| a.0.cmp(b.0)) {
        match item {
            EitherOrBoth::Both(e, a) if e == a => println!("  ok      {} x{}", e.0, e.1),
            EitherOrBoth::Both(e, a) => {
                problems += 1;
                println!("  count   {}: expected {}, found {} ({:+})", e.0, e.1, a.1, a.1 - e.1);
            }
            EitherOrBoth::Left(e) => {
                problems += 1;
                println!("  missing {} x{}", e.0, e.1);
            }
            EitherOrBoth::Right(a) => {
                problems += 1;
                println!("  extra   {} x{}", a.0, a.1);
            }
        }
    }

    println!("-- zips");
    let names = ["a", "b", "c"];
    let widths = [3usize, 5, 7];
    for (i, name, w) in izip!(1.., names, &widths) {
        println!("  {i}|{name:^w$}|", w = *w);
    }
    println!("  multizip {:?}", multizip((names, widths, "xyz".chars())).collect_vec());
    for pair in names.iter().zip_longest([10, 20, 30, 40].iter()) {
        println!("  {:?} left={:?} has_right={}", pair, pair.as_ref().left(), pair.has_right());
    }
    println!("  interleave {}", [1, 3].into_iter().interleave([2, 4, 6, 8]).join(" "));
    println!("  shortest   {}", [1, 3].into_iter().interleave_shortest([2, 4, 6, 8]).join(" "));

    if problems > 0 {
        eprintln!("{problems} inventory problems");
        return ExitCode::from(problems);
    }
    ExitCode::SUCCESS
}
