use std::sync::mpsc; use std::thread;
fn inc(xs: &[i32], out: &mut [String]) { for (x, y) in xs.iter().zip(out.iter_mut()) { *y = format!("<{x}>"); } }
fn main() { let mut o = vec![String::new(); 3]; inc(&[1, 2, 3], &mut o); println!("{o:?}"); let mut v = vec![0; 4]; for (a, b) in [1, 2, 3, 4].chunks(2).zip(v.chunks_mut(2)) { for (x, y) in a.iter().zip(b) { *y = *x; } } println!("{v:?}");
 fn gen<U: Clone + Default>(f: impl Fn(i32) -> U) -> Vec<U> { let mut o = vec![U::default(); 2]; for b in o.chunks_mut(1) { for (x, y) in [7].iter().zip(b) { *y = f(*x); } } o } println!("{:?}", gen(|x| x.to_string()));
 let (tx, rx) = mpsc::channel(); let t2 = tx.clone(); let h = thread::spawn(move || { for m in rx { if m == 1 { break; } } 5 }); tx.send(1).unwrap(); h.join().unwrap(); println!("{}", t2.send(3).is_err());
 let (tx, rx) = mpsc::channel(); tx.send(1).unwrap(); for m in rx { if m == 1 { break; } } println!("{}", tx.send(3).is_err()); let (tx, rx) = mpsc::channel(); tx.send(1).unwrap(); let mut it = rx.into_iter(); println!("{:?}", it.next()); drop(it); println!("{}", tx.send(3).is_err()); }
