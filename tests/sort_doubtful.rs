// Comparisons that never say Equal, or that contradict themselves when there is a NaN.
use std::cmp::Ordering::{self, *};
#[derive(Debug, Clone, Copy, PartialEq)] struct P { x: f64, i: usize }
fn by(a: &P, b: &P) -> Ordering { if a.x < b.x { Less } else { Greater } }
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)] struct F(f64); impl Eq for F {} impl Ord for F { fn cmp(&self, o: &Self) -> Ordering { self.partial_cmp(o).unwrap_or(Equal) } }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] struct R(i32, usize); impl Ord for R { fn cmp(&self, o: &Self) -> Ordering { if self.0 < o.0 { Greater } else if self.0 > o.0 { Less } else { Equal } } } impl PartialOrd for R { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for n in [3usize, 9, 19, 25, 40, 64, 120, 500] { for k in [3, 5, 17] {
        let v: Vec<f64> = (0..n).map(|i| if i * 5 % k == 1 { f64::NAN } else { (i * 7 % 11) as f64 }).collect();
        for w in 0..5 { let v = v.clone(); let r = std::panic::catch_unwind(move || { let mut a = v.clone(); match w { 0 => a.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Equal)), 1 => a.sort_by(|a, b| b.partial_cmp(a).unwrap_or(Less)), 2 => a.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap_or(Equal)), 3 => a.sort_by_key(|x| F(*x)), _ => { let mut f: Vec<F> = a.iter().map(|x| F(*x)).collect(); f.sort(); a = f.iter().map(|f| f.0).collect(); } } format!("{a:?}") }); println!("{n} {k} {w} {}", r.unwrap_or("panic".into())); }
        let mut r: Vec<R> = (0..n).map(|i| R((i * 5 % k) as i32, i)).collect(); r.sort(); println!("{r:?}"); r.sort_by_key(|x| (std::cmp::Reverse(R(x.1 as i32 % 4, 0)), 1)); println!("{r:?}"); 
    } }
    for n in [3, 10, 30, 200] {
        let v: Vec<P> = (0..n).map(|i| P { x: (i * 7 % 5) as f64, i }).collect();
        let show = |v: &[P]| println!("{:?}", v.iter().map(|p| p.i).take(40).collect::<Vec<_>>());
        let mut a = v.clone(); a.sort_by(|a, b| if a.x < b.x { Less } else { Greater }); show(&a); let mut a = v.clone(); a.sort_by(by); show(&a);
        let mut a = v.clone(); a.sort_by(|a, b| if a.x > b.x { Less } else if a.x < b.x { Greater } else { Equal }); show(&a); let mut a = v.clone(); a.sort_by(|a, b| b.x.partial_cmp(&a.x).unwrap()); show(&a); let mut a = v.clone(); a.sort_by(|a, b| match a.x < b.x { true => Less, false => Greater }); show(&a);
        let mut a = v.clone(); a.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap().then(Greater)); show(&a); let mut a = v.clone(); a.sort_by(|a, b| (b.x as i64 - a.x as i64).cmp(&0)); show(&a);
        println!("{:?} {:?}", v.iter().max_by(|a, b| by(a, b)).map(|p| p.i), v.iter().min_by(|a, b| by(a, b)).map(|p| p.i));
    }
}
