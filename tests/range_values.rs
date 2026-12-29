use std::ops::{Range, RangeInclusive, RangeFrom, RangeTo, RangeToInclusive};
fn mk<T>(a: T, b: T) -> Range<T> { Range { start: a, end: b } }
fn main() { more();
    let r = Range { start: 1, end: 4 }; println!("{:?} {} {:?}", r, r.len(), r.clone().sum::<i32>());
    let Range { start, end } = r; println!("{start} {end}");
    let Range { start: a, .. } = mk('a', 'c'); println!("{a} {:?}", mk("x".to_string(), "y".to_string()));
    let v = [1, 2, 3, 4]; println!("{:?} {:?} {:?}", &v[RangeFrom { start: 2 }], &v[RangeTo { end: 1 }], &v[RangeToInclusive { end: 1 }]);
    match mk(2, 5) { Range { start: 0, .. } => println!("zero"), Range { start, end: 5 } => println!("five {start}"), _ => println!("other") }
    let mut r = mk(0u8, 3); r.start += 1; r = Range { end: 9, ..r }; println!("{:?} {:?}", r, RangeInclusive::new(1, 2)); struct S { r: Range<usize> } let s = S { r: 0..3 }; let S { r: Range { start, end } } = s; println!("{}", start + end);
    if let Some(Range { start, end }) = Some(3..4) { println!("{}", start * end); }
}
#[derive(Default, Debug, Clone, PartialEq)] struct Tok { span: Range<usize>, all: std::ops::RangeFull, n: Option<Range<char>>, t: Range<String> }
pub fn more() { let r: Range<i32> = Default::default(); println!("{:?} {:?} {}", r, Tok::default(), Tok::default().span.is_empty()); }
