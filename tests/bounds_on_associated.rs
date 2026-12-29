// Bounds on associated types where they are named: `I: IntoIterator<Item: Into<f64>>`.
trait Tr { type A; fn a(&self) -> Self::A; } impl Tr for u8 { type A = i32; fn a(&self) -> i32 { 7 } } trait Show { fn show(&self) -> String; } impl Show for i32 { fn show(&self) -> String { format!("i{self}") } } impl Show for String { fn show(&self) -> String { format!("s{self}") } }
fn one<T: Tr<A: Show + Into<i64>>>(t: T) -> (String, i64) { let a = t.a(); let s = a.show(); let n = t.a().into(); (s, n) }
fn two(t: impl Tr<A: Show>) -> String { t.a().show() }
fn three(it: impl IntoIterator<Item: Show + Clone>) -> Vec<String> { it.into_iter().map(|x| x.clone().show()).collect() }
fn four<I: IntoIterator<Item: Into<f64>>>(it: I) -> f64 { it.into_iter().map(Into::into).sum() }
fn five<I: IntoIterator<Item: IntoIterator<Item: AsRef<str>>>>(it: I) -> usize { it.into_iter().flatten().map(|s| s.as_ref().len()).sum() }
fn six<T: std::str::FromStr<Err: std::fmt::Display>>(s: &str) -> String { match s.parse::<T>() { Ok(_) => "ok".into(), Err(e) => e.to_string() } }
fn seven<T>(t: T) -> i64 where T: Tr<A: Into<i64> + Copy> { let x = t.a(); x.into() + 1 }
fn main() { println!("{:?} {} {:?} {} {} {} {}", one(1u8), two(2u8), three(vec![1, 2]), four([1i32, 2]), five([vec!["a", "bc"]]), six::<bool>("x"), seven(3u8)); println!("{}", four(vec![1.5f32])); }
