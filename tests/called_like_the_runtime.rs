fn part(x: i32) -> i32 { x + 1 } fn hollow(x: i32) -> i32 { x + 2 } fn put_in(x: i32) -> i32 { x + 3 } fn look_in(x: i32) -> i32 { x + 4 } fn husk(x: i32) -> i32 { x + 5 }
fn move_out(x: i32) -> i32 { x + 6 } fn with_parts(x: i32) -> i32 { x + 7 } fn adopt_part(x: i32) -> i32 { x + 8 } fn trade_part(x: i32) -> i32 { x + 9 } fn copy_part(x: i32) -> i32 { x + 10 } fn ref_at(x: i32) -> i32 { x + 11 } fn order_key(x: i32) -> i32 { x + 11 }
fn drop_fields(x: i32) -> i32 { x } fn deconstruct(x: i32) -> i32 { x } fn unit(x: i32) -> i32 { x }
struct S { a: i32 }
impl S { fn f(&self) -> i32 { part(self.a) + hollow(1) + put_in(1) + look_in(1) + husk(1) + move_out(1) + with_parts(1) + adopt_part(1) + trade_part(1) + copy_part(1) + ref_at(1) + order_key(1) + drop_fields(1) + deconstruct(1) + unit(1) } }
fn main() { println!("{}", S { a: 1 }.f()); }
