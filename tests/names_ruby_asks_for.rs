// Ruby converts things by calling `to_str` and its like, and a function of that name must not answer.
#[derive(Debug, Clone, PartialEq)]
struct Pair { left: i32, right: Vec<String> }
fn to_str() -> i32 { 3 }
fn to_ary() -> i32 { 4 }
fn to_hash() -> i32 { 5 }
fn to_proc() -> i32 { 6 }
fn to_int() -> i32 { 7 }
fn to_path() -> i32 { 8 }
struct Path(i32);
impl Path { fn to_str(&self) -> String { format!("p{}", self.0) } fn to_ary(&self) -> i32 { self.0 } fn to_path(&self) -> i32 { -self.0 } }
fn main() {
    let p = Pair { left: to_str() + to_ary(), right: vec!["a".to_string(); 2] };
    let Pair { left, right } = p.clone();
    println!("{left} {right:?} {} {}", p == p.clone(), p.right.join("-"));
    let nested = vec![vec![Path(1), Path(2)], vec![Path(3)]];
    println!("{} {}", to_hash() + to_proc() + to_int() + to_path(), nested.concat_all());
}
trait All { fn concat_all(&self) -> String; }
impl All for Vec<Vec<Path>> { fn concat_all(&self) -> String { self.iter().flatten().map(|p| format!("{}{}{};", p.to_str(), p.to_ary(), p.to_path())).collect() } }
