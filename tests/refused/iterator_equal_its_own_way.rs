// refused: Flame Fusion does not know how to go by the `eq` that `Loud` has of its own through `ne`
struct Loud(u32);
impl Iterator for Loud {
    type Item = u32;
    fn next(&mut self) -> Option<u32> { if self.0 == 0 { None } else { self.0 -= 1; Some(self.0) } }
    fn eq<I: IntoIterator>(self, _: I) -> bool where u32: PartialEq<I::Item> { true }
}
fn main() { println!("{} {}", Loud(3).eq([1u32]), Loud(3).ne([1u32])); }
