fn main() { std::panic::set_hook(Box::new(|i| println!("{} at {}", i.payload().downcast_ref::<String>().cloned().or(i.payload().downcast_ref::<&str>().map(|s| s.to_string())).unwrap(), i.location().unwrap().column())));
 for s in ["日本", "a", ""] { for a in 0..8usize { for b in 0..8usize { println!("{s} {a} {b}");
  for k in 0..5 { let r = std::panic::catch_unwind(|| match k { 0 => s[a..b].len(), 1 => s[a..=b].len(), 2 => s[..b].len(), 3 => s[..=b].len(), _ => s[a..].len() }); println!("{:?}", r.ok()); } } }
  let mut r = 1..=1; r.next(); println!("{:?}", std::panic::catch_unwind(|| s[r].len()).ok()); let mut r = 1..=9; for _ in 0..9 { r.next(); } println!("{:?}", std::panic::catch_unwind(|| s[r].len()).ok());
  let mut r = 1..=1; r.next(); println!("{:?} {:?}", s.get(r), s.get(1..=1)); }
 let v = [1, 2, 3]; for a in 0..5usize { for b in 0..5usize { for k in 0..5 { let r = std::panic::catch_unwind(|| match k { 0 => v[a..b].len(), 1 => v[a..=b].len(), 2 => v[..b].len(), 3 => v[..=b].len(), _ => v[a..].len() }); println!("{:?}", r.ok()); } } } let mut r = 1..=1; r.next(); println!("{:?}", std::panic::catch_unwind(|| v[r].len()).ok()); let mut r = 9..=9; r.next(); println!("{:?}", std::panic::catch_unwind(|| v[r].len()).ok());
}
