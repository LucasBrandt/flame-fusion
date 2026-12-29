trait Offset<S = Self> { fn offset_from(&self, start: &S) -> usize; }
impl Offset for &[u8] { fn offset_from(&self, start: &Self) -> usize { let f = (*start).as_ptr(); let s = (*self).as_ptr(); assert!(f <= s); s as usize - f as usize } }
impl Offset for &str { fn offset_from(&self, start: &Self) -> usize { self.as_bytes().offset_from(&start.as_bytes()) } }
struct L<'i> { init: &'i str, input: &'i str }
impl<'i> L<'i> { fn next(&mut self, n: usize) -> &'i str { let (a, b) = self.input.split_at(n); self.input = b; a } fn at(&self) -> usize { self.input.offset_from(&self.init) } }
fn off(a: &[u8], b: &[u8]) -> isize { b.as_ptr() as isize - a.as_ptr() as isize }
fn main() { more();
    let t = String::from("hello world, this");
    let mut l = L { init: &t, input: &t };
    println!("{}", l.at()); println!("{:?} {}", l.next(3), l.at()); println!("{:?} {}", l.next(5), l.at());
    let w: Vec<&str> = t.split(' ').collect();
    println!("{:?}", w.iter().map(|x| off(t.as_bytes(), x.as_bytes())).collect::<Vec<_>>());
    println!("{:?}", w.iter().map(|x| x.as_ptr() as usize - t.as_ptr() as usize).collect::<Vec<_>>());
    println!("{:?}", w[1..].iter().map(|x| off(w[0].as_bytes(), &x.as_bytes()[1..])).collect::<Vec<_>>());
    let s: &'static str = "abc def"; let p = &s[4..]; println!("{}", off(s.as_bytes(), p.as_bytes()));
}
fn at(w: &str, x: &str) -> usize { x.as_ptr() as usize - w.as_ptr() as usize }
pub fn more() {
    let t = String::from("añb, cd\n\nef,, g\r\nh"); let t = t.as_str();
    let sep = ", ".to_string();
    println!("{:?} {:?}", at(t, t.get(1..4).unwrap()), at(t, t.get(..4).unwrap()));
    println!("{:?}", t.lines().map(|l| (l, at(t, l))).collect::<Vec<_>>());
    println!("{:?}", t.split(&sep).map(|l| (l, at(t, l))).collect::<Vec<_>>());
    println!("{:?}", t.split(sep.as_str()).map(|l| (l, at(t, l))).collect::<Vec<_>>());
    println!("{:?}", t.splitn(2, sep.as_str()).map(|l| (l, at(t, l))).collect::<Vec<_>>());
    println!("{:?}", t.split(|c| c == ',' || c == 'ñ').map(|l| (l, at(t, l))).collect::<Vec<_>>());
    println!("{:?}", t.split_inclusive('\n').map(|l| (l, at(t, l))).collect::<Vec<_>>());
    println!("{:?}", t.match_indices(',').map(|(i, l)| (i, at(t, l))).collect::<Vec<_>>());
    let mut c = t.chars(); c.next(); println!("{}", at(t, c.as_str())); c.next(); c.next_back(); println!("{} {:?}", at(t, c.as_str()), c.as_str());
    let mut c = t.char_indices(); c.next(); c.next(); println!("{} {}", at(t, c.as_str()), c.offset()); let d = c.clone(); c.next(); println!("{} {}", at(t, d.as_str()), at(t, c.as_str()));
    let (a, b) = t.split_at_checked(4).unwrap(); println!("{} {}", at(t, a), at(t, b));
    let r = t.trim_end().rsplit_once("\n").unwrap(); println!("{} {}", at(t, r.0), at(t, r.1));
}
