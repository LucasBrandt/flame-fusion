// refused: Flame Fusion does not know how to go by the `sum` that `Loud` has of its own through `impl Iterator`
struct Loud(u32);
impl Iterator for Loud {
    type Item = u32;
    fn next(&mut self) -> Option<u32> { if self.0 == 0 { None } else { self.0 -= 1; Some(self.0) } }
    fn sum<S: std::iter::Sum<u32>>(self) -> S { std::iter::once(1000).sum() }
}
fn hidden() -> impl Iterator<Item = u32> { Loud(3) }
fn main() { println!("{} {}", Loud(3).sum::<u32>(), hidden().sum::<u32>()); }
