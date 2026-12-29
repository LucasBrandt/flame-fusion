// Functions of a trait called by path, where only a bound says which version of the trait.
trait IntoSpans<S> { fn into_spans(self) -> S; }
#[derive(Clone, Copy, Debug)] struct Span(u8);
impl IntoSpans<[Span; 1]> for Span { fn into_spans(self) -> [Span; 1] { [self] } }
impl IntoSpans<[Span; 2]> for Span { fn into_spans(self) -> [Span; 2] { [self, self] } }
enum Never {}
impl<S> IntoSpans<S> for Never { fn into_spans(self) -> S { match self {} } }
impl<S> IntoSpans<S> for u8 where Span: IntoSpans<S> { fn into_spans(self) -> S { Span(self).into_spans() } }
fn a<T: IntoSpans<[Span; 1]>>(s: T) -> Span { IntoSpans::into_spans(s)[0] }
fn b<T: IntoSpans<[Span; 2]>>(s: T) -> Span { s.into_spans()[1] }
fn c<T>(s: T) -> usize where T: IntoSpans<[Span; 2]> { let x = <T as IntoSpans<_>>::into_spans(s); x.len() }
fn d<T>(s: T) -> usize where T: IntoSpans<[Span; 2]> { let x = T::into_spans(s); x.len() }
fn main() {
    println!("{:?} {:?} {} {}", a(Span(1)), b(Span(2)), c(Span(3)), d(Span(4)));
    println!("{:?} {:?} {} {}", a(5), b(6), c(7), d(8));
    let f: fn(Never) -> Span = a; let _ = f; let g: fn(Never) -> usize = c; let _ = g;
}
