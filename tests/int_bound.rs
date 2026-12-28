trait Counter { fn bump(&mut self) -> u32; }
impl Counter for u32 { fn bump(&mut self) -> u32 { *self += 1; *self } }
impl<C: Counter> Counter for Box<C> { fn bump(&mut self) -> u32 { (**self).bump() * 10 } }
fn twice(mut c: impl Counter) -> u32 { c.bump(); c.bump() }
fn main() {
    println!("{}", twice(1));
}
