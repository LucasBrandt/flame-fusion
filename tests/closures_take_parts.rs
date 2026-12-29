struct L(&'static str); impl Drop for L { fn drop(&mut self) { println!("drop {}", self.0); } }
struct P { n: i32, l: L } enum One { V(i32, L) } enum Two { A(i32, L), B }
fn main() {
 { println!("struct"); let mut t = P { n: 1, l: L("a") }; let c = move || match t { P { n, .. } => println!("{n}") }; println!("made"); t = P { n: 2, l: L("b") }; println!("assigned"); c(); println!("{}", t.l.0); }
 { println!("tuple"); let mut t = (1, L("a")); let c = move || { let (n, _) = t; println!("{n}") }; println!("made"); t = (2, L("b")); println!("assigned"); c(); println!("{}", t.0); }
 { println!("one"); let mut t = One::V(1, L("a")); let c = move || match t { One::V(n, _) => println!("{n}") }; println!("made"); t = One::V(2, L("b")); println!("assigned"); c(); let One::V(n, _) = t; println!("{n}"); }
 { println!("two"); let mut t = Two::A(1, L("a")); let c = move || match t { Two::A(n, _) => println!("{n}"), Two::B => {} }; println!("made"); t = Two::A(2, L("b")); println!("assigned"); c(); drop(c); println!("end"); drop(t); let _ = Two::B; }
 { println!("wild"); let t = One::V(1, L("a")); let c = move || match t { One::V(_, _) => println!("x") }; println!("made"); drop(t); c(); }
 { println!("iflet"); let t = One::V(1, L("a")); let c = move || { let One::V(ref n, _) = t; println!("{n}") }; println!("made"); drop(t); c(); }
 { println!("part"); let t = P { n: 1, l: L("a") }; let c = move || { let P { l, .. } = t; println!("{}", l.0) }; println!("made {}", t.n); c(); println!("end"); }
 { println!("onepart"); let t = (One::V(1, L("a")), L("z")); let c = move || match t.0 { One::V(n, _) => println!("{n}") }; println!("made"); drop(t.1); c(); println!("end"); }
}
