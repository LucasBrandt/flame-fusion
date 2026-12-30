// How far one text is into another, by way of their bytes and without a `&mut` to say so.
trait Offset { fn off(&self, start: &Self) -> usize; }
impl<'a, T> Offset for &'a [T] {
    fn off(&self, start: &Self) -> usize {
        let fst = (*start).as_ptr();
        let snd = (*self).as_ptr();
        assert!(fst <= snd);
        (snd as usize - fst as usize) / std::mem::size_of::<T>()
    }
}
impl<'a> Offset for &'a str { fn off(&self, start: &Self) -> usize { self.as_bytes().off(&start.as_bytes()) } }
fn next<'a>(input: &mut &'a str, n: usize) -> &'a str { let (a, b) = input.split_at(n); *input = b; a }
fn cut<'a>(input: &mut &'a str, n: usize) -> &'a str { let a = &input[..n]; *input = &input[n..]; a }
struct Holder<'a> { input: &'a str, start: &'a str }
impl<'a> Holder<'a> {
    fn go(&mut self) -> usize { next(&mut self.input, 2); cut(&mut self.input, 1); self.input.off(&self.start) }
}
fn after<'a>(text: &'a str, n: usize) -> &'a str { &text[n..] }
fn main() {
    let text = String::from("one + two");
    println!("{} {}", after(&text, 4).off(&text.as_str()), text.trim_start_matches("one").off(&text.as_str()));
    let mut input = text.as_str();
    let start = input;
    next(&mut input, 3);
    println!("{}", input.off(&start));
    cut(&mut input, 2);
    println!("{} {:?}", input.off(&start), input);
    let mut h = Holder { input, start };
    println!("{} {:?}", h.go(), h.input);
    next(&mut h.input, 1);
    println!("{}", h.input.off(&start));
}
