trait C<T> { fn same(&self, t: T) -> bool; } trait D: C<i64> + C<u64> {} trait Say { fn say(&self) -> String; }
impl C<i64> for i64 { fn same(&self, t: i64) -> bool { *self == t } } impl C<u64> for i64 { fn same(&self, t: u64) -> bool { *self == t as i64 } } impl D for i64 {} impl Say for u8 { fn say(&self) -> String { format!("u8 {}", !self) } } impl Say for f32 { fn say(&self) -> String { format!("f32 {}", self / 3.0) } }
fn w(c: &dyn D) -> bool { c.same(22_i64) && c.same(22_u64) } fn s(x: &dyn Say) { println!("{}", x.say()); } fn sb(x: Box<dyn Say>) { println!("{}", x.say()); }
fn main() { println!("{}", w(&22)); s(&5); s(&1.0); sb(Box::new(6)); let v: Vec<Box<dyn Say>> = vec![Box::new(1), Box::new(1.0)]; for x in v { println!("{}", x.say()); } let r: &dyn Say = &7; s(r); }
