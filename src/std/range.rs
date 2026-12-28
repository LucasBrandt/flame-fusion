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
new_range_iter!(RangeFrom, RangeFromIter);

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
