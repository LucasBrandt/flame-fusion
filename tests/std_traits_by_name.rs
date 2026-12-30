// Methods of std's traits by the name of the trait, for std's types and the program's own.
struct Bag(Vec<i32>);
impl Extend<i32> for Bag { fn extend<I: IntoIterator<Item = i32>>(&mut self, items: I) { for i in items { self.0.push(i); } } }
impl Extend<Bag> for Bag { fn extend<I: IntoIterator<Item = Bag>>(&mut self, bags: I) { for b in bags { self.0.extend(b.0); } } }
impl std::str::FromStr for Bag { type Err = String; fn from_str(s: &str) -> Result<Bag, String> { s.split(' ').map(|x| x.parse::<i32>().map_err(|e| e.to_string())).collect::<Result<_, _>>().map(Bag) } }
struct Down(u8);
impl Iterator for Down { type Item = u8; fn next(&mut self) -> Option<u8> { if self.0 == 0 { None } else { self.0 -= 1; Some(self.0) } } }
impl DoubleEndedIterator for Down { fn next_back(&mut self) -> Option<u8> { println!("back"); None } }
impl ExactSizeIterator for Down { fn len(&self) -> usize { self.0 as usize } }
fn main() {
    let mut v = vec![1]; Extend::extend(&mut v, Some(2)); Extend::extend(&mut v, [3, 4].iter().copied()); println!("{:?}", v);
    let mut s = String::new(); Extend::extend(&mut s, ['a', 'b']); Extend::extend(&mut s, vec!["cd"]); println!("{}", s);
    let mut m = std::collections::BTreeMap::new(); Extend::extend(&mut m, [(1, 'x')]); println!("{:?}", m);
    let mut b = Bag(vec![]); Extend::extend(&mut b, Some(5)); Extend::extend(&mut b, Some(Bag(vec![6]))); println!("{:?}", b.0);
    let mut i = [3, 4, 5].iter(); println!("{:?} {}", DoubleEndedIterator::next_back(&mut i), ExactSizeIterator::len(&i));
    let mut d = Down(3); println!("{:?} {} {:?}", DoubleEndedIterator::next_back(&mut d), ExactSizeIterator::len(&d), Iterator::next(&mut d));
    println!("{:?}", Iterator::rev([1, 2].iter()).collect::<Vec<_>>());
}
