// A pair of Bounds is a range wherever a range of positions is wanted.
use std::ops::Bound::{self, Excluded, Included, Unbounded};
use std::panic::catch_unwind;

fn said(f: impl FnOnce() -> String + std::panic::UnwindSafe) -> String {
    match catch_unwind(f) {
        Ok(s) => s,
        Err(e) => format!("panic: {}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap()),
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let pairs: Vec<(Bound<usize>, Bound<usize>)> = vec![
        (Unbounded, Unbounded), (Included(2), Excluded(4)), (Excluded(1), Included(4)), (Included(6), Unbounded),
        (Excluded(5), Excluded(6)), (Included(6), Included(5)), (Excluded(6), Unbounded), (Unbounded, Included(6)),
        (Included(4), Excluded(2)), (Excluded(3), Excluded(3)), (Excluded(usize::MAX), Unbounded), (Unbounded, Included(usize::MAX)),
    ];
    for p in pairs {
        println!("{:?}", p);
        let list = [0, 1, 2, 3, 4, 5];
        println!("  index {}", said(move || format!("{:?}", &list[p])));
        println!("  index_mut {}", said(move || { let mut l = list; l[p].reverse(); format!("{:?}", l) }));
        println!("  get {:?}", list.get(p));
        let mut l = list;
        if let Some(part) = l.get_mut(p) { part.fill(9); }
        println!("  get_mut {:?}", l);
        println!("  drain {}", said(move || { let mut v = list.to_vec(); let d: Vec<i32> = v.drain(p).collect(); format!("{:?} {:?}", d, v) }));
        println!("  splice {}", said(move || { let mut v = list.to_vec(); v.splice(p, [7, 8]); format!("{:?}", v) }));
        println!("  str {}", said(move || format!("{:?}", &"abcdef"[p])));
        println!("  str get {:?}", "abcdef".get(p));
        println!("  replace_range {}", said(move || { let mut s = String::from("abcdef"); s.replace_range(p, "XYZ"); s }));
        println!("  string drain {}", said(move || { let mut s = String::from("abcdef"); let d: String = s.drain(p).collect(); format!("{} {}", d, s) }));
    }
    println!("{}", said(|| { let mut s = String::from("a世b"); s.replace_range((Excluded(1), Unbounded), ""); s }));
    println!("{}", said(|| "a世b"[(Included(2), Unbounded)].to_string()));
}
