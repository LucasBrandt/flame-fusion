use std::collections::*;
fn main() { more();
 let mut m = HashMap::new(); m.insert(1, 2); println!("{}", m.capacity());  println!("{:?}", m);
 println!("{}", vec![1, 2, 3].iter().rev().skip(1).collect::<Vec<_>>().capacity());
 println!("{} {} {}", "héllo wörld".chars().collect::<String>().capacity(), "abc".chars().rev().collect::<String>().capacity(), ["ab", "cd", "efghijklm"].iter().copied().collect::<String>().capacity()); println!("{} {}", vec!["ab".to_string(), "cdefghijkl".to_string()].into_iter().collect::<String>().capacity(), ["x", "y"].concat().capacity()); println!("{} {}", "abc".to_uppercase().len(), "x".repeat(10).capacity());
println!("{} {}", 12345.to_string().capacity(), "lit".to_string().capacity()); println!("{} {} {}", format!("{}", 5).capacity(), format!("abc{}", "de").capacity(), format!("{}-{}", "abcdefgh", "ijklmnopqrst").capacity()); println!("{}", format!("literal").capacity());
}
#[allow(dead_code)] fn more() { let (a, b, c) = (5, "de", "ijklmnopqrst".to_string()); println!("{} {} {}", format!("{}", a).capacity(), format!("abc{}", b).capacity(), format!("{}-{}", c, c).capacity()); println!("{} {}", format!("{a}: {b:>10}, {c:?} and a longer tail").capacity(), format!("{a:?}{b}{c}").capacity()); println!("{:?} {:?} {:?}", (-5i64).to_string().capacity(), 5u64.to_string().capacity(), 1i128.to_string().capacity()); 
let m: HashMap<i32, i32> = (0..3).map(|x| (x, x)).collect(); println!("{} {} {:?}", m.keys().collect::<Vec<_>>().capacity(), m.values().copied().collect::<Vec<_>>().capacity(), m.iter().size_hint()); println!("{:?} {:?} {:?}", "a b".split(' ').size_hint(), "ab".char_indices().size_hint(), "ab".bytes().size_hint()); }
