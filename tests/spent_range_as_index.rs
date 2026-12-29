// A RangeInclusive that has been iterated to its end, as an index.
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut i = 0..=6; i.by_ref().count();
    println!("{:?}", std::panic::catch_unwind(move || { let v = [0, 1, 2, 3, 4, 5]; v[i].len() }).unwrap_err().downcast_ref::<String>());
    let mut i = 0..=5; i.by_ref().count(); println!("{:?}", [0, 1, 2, 3, 4, 5][i.clone()].len());
    println!("{:?}", "abcdef".get(i));
    let mut i = 0..=2; i.by_ref().count(); println!("{:?} {:?}", &[0, 1, 2, 3][i.clone()], &"abcd"[i]);
    let mut i = 0..=6;
    i.by_ref().count();
    println!("{:?}", std::panic::catch_unwind(move || "abcdef"[i].len()).unwrap_err().downcast_ref::<String>());
}
