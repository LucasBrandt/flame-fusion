fn main() { let v = vec![(); 1 << 25]; println!("{}", v.len()); let mut n = 0u64; for _ in v.iter().take(3) { n += 1; } println!("{n} {:?} {:?} {}", v.last(), v.get(1 << 25), v[5..10].len());
  let mut w = v; println!("{:?} {} {}", w.pop(), w.len(), w.is_empty()); let a = [(); 1 << 50]; println!("{}", a.len()); println!("{:?}", a.first()); }
