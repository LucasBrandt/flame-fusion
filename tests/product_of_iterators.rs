// A product of two iterators, after itertools.
#[derive(Clone)]
pub struct Product<I, J>
where
    I: Iterator,
{
    a: I,
    /// `a_cur` is `None` while no item have been taken out of `a` (at definition).
    /// Then `a_cur` will be `Some(Some(item))` until `a` is exhausted,
    /// in which case `a_cur` will be `Some(None)`.
    a_cur: Option<Option<I::Item>>,
    b: J,
    b_orig: J,
}

/// Create a new cartesian product iterator
///
/// Iterator element type is `(I::Item, J::Item)`.
pub fn cartesian_product<I, J>(i: I, j: J) -> Product<I, J>
where
    I: Iterator,
    J: Clone + Iterator,
    I::Item: Clone,
{
    Product {
        a_cur: None,
        a: i,
        b: j.clone(),
        b_orig: j,
    }
}

impl<I, J> Iterator for Product<I, J>
where
    I: Iterator,
    J: Clone + Iterator,
    I::Item: Clone,
{
    type Item = (I::Item, J::Item);

    fn next(&mut self) -> Option<Self::Item> {
        let Self {
            a,
            a_cur,
            b,
            b_orig,
        } = self;
        let elt_b = match b.next() {
            None => {
                *b = b_orig.clone();
                match b.next() {
                    None => return None,
                    Some(x) => {
                        *a_cur = Some(a.next());
                        x
                    }
                }
            }
            Some(x) => x,
        };
        a_cur
            .get_or_insert_with(|| a.next())
            .as_ref()
            .map(|a| (a.clone(), elt_b))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        // Not ExactSizeIterator because size may be larger than usize
        // Compute a * b_orig + b for both lower and upper bound
        let mut sh = hmul(self.a.size_hint(), self.b_orig.size_hint());
        if matches!(self.a_cur, Some(Some(_))) {
            sh = hadd(sh, self.b.size_hint());
        }
        sh
    }

    fn fold<Acc, G>(self, mut accum: Acc, mut f: G) -> Acc
    where
        G: FnMut(Acc, Self::Item) -> Acc,
    {
        // use a split loop to handle the loose a_cur as well as avoiding to
        // clone b_orig at the end.
        let Self {
            mut a,
            a_cur,
            mut b,
            b_orig,
        } = self;
        if let Some(mut elt_a) = a_cur.unwrap_or_else(|| a.next()) {
            loop {
                accum = b.fold(accum, |acc, elt| f(acc, (elt_a.clone(), elt)));

                // we can only continue iterating a if we had a first element;
                if let Some(next_elt_a) = a.next() {
                    b = b_orig.clone();
                    elt_a = next_elt_a;
                } else {
                    break;
                }
            }
        }
        accum
    }
}
type H = (usize, Option<usize>);
fn hmul(a: H, b: H) -> H { let hi = match (a.1, b.1) { (Some(x), Some(y)) => x.checked_mul(y), (Some(0), None) | (None, Some(0)) => Some(0), _ => None }; (a.0.saturating_mul(b.0), hi) }
fn hadd(a: H, b: H) -> H { let hi = match (a.1, b.1) { (Some(x), Some(y)) => x.checked_add(y), _ => None }; (a.0.saturating_add(b.0), hi) }
struct Un<I>(I); impl<I: Iterator> Iterator for Un<I> { type Item = I::Item; fn next(&mut self) -> Option<I::Item> { self.0.next() } }
fn show<I: Iterator + Clone>(it: &I) where I::Item: std::fmt::Debug { let mut s = it.clone(); for _ in 0..7 { println!("{} {} {:?} {:?} {:?}", s.clone().count(), Un(s.clone()).count(), s.size_hint(), s.clone().last(), s.clone().collect::<Vec<_>>().len()); s.next(); } }
fn main() {
    let (a, b) = (vec![1u8, 2, 3], vec![4u8, 5]); show(&cartesian_product(a.clone().into_iter(), b.clone().into_iter())); show(&cartesian_product(a.iter(), b.iter()));
    show(&cartesian_product(cartesian_product(a.clone().into_iter(), b.clone().into_iter()), vec![7u8, 8].into_iter()));
    show(&cartesian_product(b.into_iter(), Vec::<u8>::new().into_iter()));
}
