use std::fmt;
use std::ops::{self, Bound, RangeBounds};

#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Range<Idx> {
    pub start: Idx,
    pub end: Idx,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct RangeInclusive<Idx> {
    pub start: Idx,
    pub last: Idx,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct RangeFrom<Idx> {
    pub start: Idx,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct RangeToInclusive<Idx> {
    pub last: Idx,
}

macro_rules! new_range {
    ($name:ident, $dots:expr, [$($start:ident)?], [$($end:ident)?], $($hi:ident)?, $($op:tt)?) => {
        impl<Idx: fmt::Debug> fmt::Debug for $name<Idx> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                $(self.$start.fmt(f)?;)?
                f.write_str($dots)?;
                $(self.$end.fmt(f)?;)?
                Ok(())
            }
        }

        impl<Idx: PartialOrd> $name<Idx> {
            pub fn contains(&self, item: &Idx) -> bool {
                true $(&& self.$start <= *item)? $(&& *item $op self.$hi)?
            }
        }
    };
}

new_range!(Range, "..", [start], [end], end, <);
new_range!(RangeInclusive, "..=", [start], [last], last, <=);
new_range!(RangeFrom, "..", [start], [], , );
new_range!(RangeToInclusive, "..=", [], [last], last, <=);

impl<Idx: PartialOrd> Range<Idx> {
    pub fn is_empty(&self) -> bool {
        !(self.start < self.end)
    }
}

impl<Idx: PartialOrd> RangeInclusive<Idx> {
    pub fn is_empty(&self) -> bool {
        !(self.start <= self.last)
    }
}

impl<T> From<ops::Range<T>> for Range<T> {
    fn from(r: ops::Range<T>) -> Range<T> {
        Range { start: r.start, end: r.end }
    }
}

impl<T> From<Range<T>> for ops::Range<T> {
    fn from(r: Range<T>) -> ops::Range<T> {
        r.start..r.end
    }
}

impl<T> From<ops::RangeInclusive<T>> for RangeInclusive<T> {
    fn from(r: ops::RangeInclusive<T>) -> RangeInclusive<T> {
        let (start, last) = r.into_inner();
        RangeInclusive { start, last }
    }
}

impl<T> From<RangeInclusive<T>> for ops::RangeInclusive<T> {
    fn from(r: RangeInclusive<T>) -> ops::RangeInclusive<T> {
        r.start..=r.last
    }
}

impl<T> From<ops::RangeFrom<T>> for RangeFrom<T> {
    fn from(r: ops::RangeFrom<T>) -> RangeFrom<T> {
        RangeFrom { start: r.start }
    }
}

impl<T> From<RangeFrom<T>> for ops::RangeFrom<T> {
    fn from(r: RangeFrom<T>) -> ops::RangeFrom<T> {
        r.start..
    }
}

impl<T> From<ops::RangeToInclusive<T>> for RangeToInclusive<T> {
    fn from(r: ops::RangeToInclusive<T>) -> RangeToInclusive<T> {
        RangeToInclusive { last: r.end }
    }
}

impl<T> From<RangeToInclusive<T>> for ops::RangeToInclusive<T> {
    fn from(r: RangeToInclusive<T>) -> ops::RangeToInclusive<T> {
        ..=r.last
    }
}

impl<T> RangeBounds<T> for Range<T> {
    fn start_bound(&self) -> Bound<&T> { Bound::Included(&self.start) }
    fn end_bound(&self) -> Bound<&T> { Bound::Excluded(&self.end) }
}

impl<T> RangeBounds<T> for RangeInclusive<T> {
    fn start_bound(&self) -> Bound<&T> { Bound::Included(&self.start) }
    fn end_bound(&self) -> Bound<&T> { Bound::Included(&self.last) }
}

impl<T> RangeBounds<T> for RangeFrom<T> {
    fn start_bound(&self) -> Bound<&T> { Bound::Included(&self.start) }
    fn end_bound(&self) -> Bound<&T> { Bound::Unbounded }
}

impl<T> RangeBounds<T> for RangeToInclusive<T> {
    fn start_bound(&self) -> Bound<&T> { Bound::Unbounded }
    fn end_bound(&self) -> Bound<&T> { Bound::Included(&self.last) }
}

macro_rules! new_range_iter {
    ($name:ident, $iter:ident) => {
        #[derive(Clone, Debug)]
        pub struct $iter<A>(ops::$name<A>);

        impl<Idx: Clone> $name<Idx> {
            pub fn iter(&self) -> $iter<Idx> {
                self.clone().into_iter()
            }
        }

        impl<Idx> IntoIterator for $name<Idx> {
            type Item = Idx;
            type IntoIter = $iter<Idx>;
            fn into_iter(self) -> $iter<Idx> {
                $iter(self.into())
            }
        }

        impl<A> Iterator for $iter<A> {
            type Item = A;
            fn next(&mut self) -> Option<A> { self.0.next() }
            fn nth(&mut self, n: usize) -> Option<A> { self.0.nth(n) }
            fn size_hint(&self) -> (usize, Option<usize>) { self.0.size_hint() }
        }
    };
}

new_range_iter!(Range, RangeIter);
new_range_iter!(RangeInclusive, RangeInclusiveIter);

trait Last {
    const LAST: Self;
    fn past(self, n: usize, checks: bool) -> Self; // n steps further, which is more than there are
}

#[at("core/src/iter/range.rs:548:1")]
fn overflow() -> ! { panic!("attempt to add with overflow") }

macro_rules! last {
    ($($t:ident)*) => { $(impl Last for $t {
        const LAST: $t = $t::MAX;
        fn past(self, n: usize, checks: bool) -> $t { if checks { overflow() } else { self.wrapping_add(n as $t) } }
    })* };
}

last!(u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize);

impl Last for char {
    const LAST: char = char::MAX;
    #[at("core/src/iter/range.rs:118:45")]
    fn past(self, _: usize, _: bool) -> char { panic!("overflow in `Step::forward`") }
}

// Unlike `start..`, this one gives the last value of its type, too, and only panics when asked for more.
#[derive(Clone, Debug)]
pub struct RangeFromIter<A> {
    start: A,
    exhausted: bool,
}

fn forward<A: Clone + Last>(from: &A, n: usize, checks: bool) -> A {
    (from.clone()..=A::LAST).nth(n).unwrap_or_else(|| from.clone().past(n, checks))
}

// Does whoever calls this check for overflow?
#[rb("$O")]
fn overflow_checks() -> bool;

impl<Idx: Clone> RangeFrom<Idx> {
    pub fn iter(&self) -> RangeFromIter<Idx> {
        self.clone().into_iter()
    }
}

impl<Idx> IntoIterator for RangeFrom<Idx> {
    type Item = Idx;
    type IntoIter = RangeFromIter<Idx>;
    fn into_iter(self) -> RangeFromIter<Idx> {
        RangeFromIter { start: self.start, exhausted: false }
    }
}

impl<A: Clone + Last + PartialEq> RangeFromIter<A> {
    fn step(&mut self, n: usize, checks: bool) -> Option<A> {
        if self.exhausted {
            self.start = forward(&self.start, 1, checks);
            self.exhausted = false;
        }
        let x = forward(&self.start, n, checks);
        self.exhausted = checks && x == A::LAST;
        self.start = if self.exhausted { x.clone() } else { forward(&x, 1, checks) };
        Some(x)
    }
    // For crates that differ from the rest of the program there (`Gen::method_call`).
    fn next_otherwise(&mut self) -> Option<A> { self.step(0, !overflow_checks()) }
    fn nth_otherwise(&mut self, n: usize) -> Option<A> { self.step(n, !overflow_checks()) }
}

impl<A: Clone + Last + PartialEq> Iterator for RangeFromIter<A> {
    type Item = A;
    fn next(&mut self) -> Option<A> { self.step(0, overflow_checks()) }
    fn nth(&mut self, n: usize) -> Option<A> { self.step(n, overflow_checks()) }
    fn size_hint(&self) -> (usize, Option<usize>) { (usize::MAX, None) }
}

impl<A> DoubleEndedIterator for RangeIter<A> {
    fn next_back(&mut self) -> Option<A> { self.0.next_back() }
    fn nth_back(&mut self, n: usize) -> Option<A> { self.0.nth_back(n) }
}

impl<A> DoubleEndedIterator for RangeInclusiveIter<A> {
    fn next_back(&mut self) -> Option<A> { self.0.next_back() }
    fn nth_back(&mut self, n: usize) -> Option<A> { self.0.nth_back(n) }
}

// Where in this is that? Both have to be parts of the same thing.
fn part_of(whole: usize, len: usize, part: usize, n: usize, size: usize) -> Option<Range<usize>> {
    let at = part.wrapping_sub(whole);
    let start = at / size;
    let end = start.wrapping_add(n);
    if at % size == 0 && start <= len && end <= len {
        Some(Range { start, end })
    } else {
        None
    }
}

impl<T> [T] {
    pub fn subslice_range(&self, sub: &[T]) -> Option<Range<usize>> {
        let size = std::mem::size_of::<T>();
        if size == 0 {
            panic!("elements are zero-sized");
        }
        part_of(self.as_ptr().addr(), self.len(), sub.as_ptr().addr(), sub.len(), size)
    }
}

impl str {
    pub fn substr_range(&self, sub: &str) -> Option<Range<usize>> {
        part_of(self.as_ptr().addr(), self.len(), sub.as_ptr().addr(), sub.len(), 1)
    }
}
