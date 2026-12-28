// Offsets of parts of strings and slices, by subtracting pointers.
fn offset(whole: &str, part: &str) -> usize { part.as_ptr() as usize - whole.as_ptr() as usize }
fn index_of<T>(all: &[T], x: &T) -> usize { (x as *const T as usize - all.as_ptr() as usize) / std::mem::size_of::<T>() }
struct Parser<'a> { src: &'a str, rest: &'a str }
impl<'a> Parser<'a> {
    fn pos(&self) -> usize { offset(self.src, self.rest) }
    fn word(&mut self) -> Option<&'a str> {
        self.rest = self.rest.trim_start();
        if self.rest.is_empty() { return None; }
        let end = self.rest.find(' ').unwrap_or(self.rest.len());
        let (w, rest) = self.rest.split_at(end);
        self.rest = rest;
        Some(w)
    }
}
#[derive(Debug, Clone, PartialEq)]
struct P(u8, u32);
fn main() {
    let text = String::from("  aa bb  aa\ncc aa ");
    for w in text.split_whitespace() { print!("{}@{} ", w, offset(&text, w)); }
    println!();
    for l in text.lines() { print!("{:?}@{} ", l, offset(&text, l)); }
    for w in text.split(' ') { print!("{:?}@{} ", w, offset(&text, w)); }
    println!();
    for w in "a--b--b".split("--") { print!("{}@{} ", w, w.len()); }
    println!("{} {} {}", offset(&text, text.trim()), offset(&text, &text[3..5]), offset(&text, text.trim().strip_prefix("a").unwrap()));
    let mut p = Parser { src: &text, rest: &text };
    while let Some(w) = p.word() { print!("{}..{} ", w, p.pos()); }
    println!();
    let (k, v) = "key=val=x".split_once('=').unwrap();
    println!("{} {}", k, v);
    let nums = [10, 20, 30, 40, 50];
    let (a, b) = nums.split_at(2);
    println!("{} {}", index_of(&nums, &b[1]), index_of(&nums, a.last().unwrap()));
    for c in nums.chunks(2) { print!("{} ", index_of(&nums, &c[0])); }
    for x in &nums[1..3] { print!("{} ", index_of(&nums, x)); }
    println!("{:?}", nums.iter().max().map(|m| index_of(&nums, m)));
    let ps = vec![P(1, 2), P(1, 2), P(3, 4)];
    let found = ps.iter().rev().find(|p| **p == P(1, 2)).unwrap();
    println!("{} {}", index_of(&ps, found), ps.iter().map(|p| index_of(&ps, p)).sum::<usize>());
    if let Some((first, rest)) = ps.split_first() { println!("{} {}", index_of(&ps, first), index_of(&ps, &rest[1])); }
    let mut s = String::from("héllo");
    unsafe { let v = s.as_mut_vec(); v.push(b'!'); v[0] = b'H'; v.insert(0, b'>'); }
    println!("{} {}", s, s.len());
    let t: (u8, u8, u8) = [1, 2, 3].into();
    let arr: [u8; 3] = t.into();
    println!("{:?} {:?}", t, arr);
}
