// A variable called `tmp`, as often as one likes, is none of those that Flame Fusion makes up.
#[derive(Debug, Clone, PartialEq)]
enum Part { Name(String), Pair(Box<Part>, Box<Part>), Many(Vec<Part>), None }
use Part::*;
fn next(n: &mut i32) -> i32 { *n += 1; *n }
fn show(p: &Part) -> String {
    let tmp = match p { Name(tmp) => tmp.clone(), Pair(tmp, tmp_1) => { let tmp = show(tmp); let tmp_2 = show(tmp_1); format!("({tmp} {tmp_2})") } Many(tmp) => { let mut out = String::new(); for tmp in tmp { let tmp = show(tmp); out += &tmp; } out } None => String::new() };
    let tmp_3 = |tmp: usize| tmp + 1;
    format!("{tmp}{}", tmp_3(tmp.len()))
}
fn places(mut a: [i32; 4], n: &mut i32) -> [i32; 4] {
    let tmp = 7;
    let take = |i: i32| { let tmp = tmp + i; tmp * 2 };
    { let tmp = next(n) as usize % 4; (a[tmp], a[next(n) as usize % 4]) = (take(1), take(next(n))); }
    for (i, tmp) in [3, 4].into_iter().enumerate() { let tmp = match tmp { 3 => { let tmp = next(n); take(tmp) } tmp => tmp + take(0) }; (a[i], a[next(n) as usize % 4]) = (tmp, take(tmp)); }
    if let [tmp, .., tmp_1] = a { a[0] = tmp + tmp_1 + take(tmp); }
    while let Some(tmp) = Some(next(n)).filter(|tmp| *tmp < 20) { let tmp = (tmp, take(tmp)); a[1] = tmp.0 + tmp.1; }
    a
}
fn many(p: &Part) -> String {
    let half = |p: &Part| if let Pair(a, _) = p { (**a).clone() } else { None };
    let mut out = String::new();
    { let tmp = 1; let tmp = tmp + 1; let tmp = tmp + 1; let tmp = tmp + 1; let tmp = tmp + 1; let say = |n: i32| format!("{tmp}{n} ");
        for n in 0..3 { match half(p) { Name(x) => out += &x, _ => out += "?" } match half(&half(p)) { Name(x) => out += &x, _ => out += "-" } match (half(p), n) { (Name(x), 1) => out += &x, _ => out += "." }
            if let Name(x) = half(p) { out += &x; } if let Name(x) = half(&Pair(Box::new(p.clone()), Box::new(None))) { out += &x; } match half(p) { Name(x) if x.len() > 5 => out += &x, x => out += &say(show(&x).len() as i32) } out += &say(n); } }
    out
}
fn main() {
    let tmp = Pair(Box::new(Name("a".into())), Box::new(Many(vec![Name("bc".into()), None, Pair(Box::new(None), Box::new(Name("d".into())))])));
    println!("{}", show(&tmp));
    println!("{}", many(&tmp));
    let mut n = 0;
    println!("{:?} {n}", places([1, 2, 3, 4], &mut n));
    let tmp = tmp.clone() == tmp;
    println!("{tmp}");
}
