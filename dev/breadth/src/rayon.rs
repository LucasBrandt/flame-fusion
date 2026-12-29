//# rayon = "1"
use rayon::prelude::*;
fn main() {
    let v: Vec<i64> = (1..=1000).collect();
    println!("{}", v.par_iter().map(|&i| i * i).sum::<i64>());
    let mut w = vec![5, 3, 9, 1];
    w.par_sort();
    println!("{w:?} {:?}", (0..10).into_par_iter().filter(|x| x % 3 == 0).collect::<Vec<_>>());
    println!("{:?}", rayon::join(|| 1 + 1, || "b"));
    println!("{:?}", v.par_chunks(300).map(|c| c.len()).collect::<Vec<_>>());
}
