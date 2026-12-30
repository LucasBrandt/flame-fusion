struct Arena { cur: std::cell::RefCell<Vec<u32>>, text: std::cell::RefCell<String> }
impl Arena {
    fn alloc(&self, xs: &[u32]) -> &mut [u32] {
        let mut c = self.cur.borrow_mut();
        let at = c.len();
        c.extend_from_slice(xs);
        let p = c.as_mut_ptr();
        unsafe { std::slice::from_raw_parts_mut(p.add(at), xs.len()) }
    }
    fn text(&self, s: &str) -> &str {
        let mut t = self.text.borrow_mut();
        let at = t.len();
        t.push_str(s);
        unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(t.as_ptr().add(at), s.len())) }
    }
    fn text2(&self, s: &str) -> &str {
        let mut t = self.text.borrow_mut();
        let at = t.len();
        t.push_str(s);
        unsafe { &*(&t[at..] as *const str) }
    }
    fn alloc2(&self, xs: &[u32]) -> &mut [u32] {
        let mut c = self.cur.borrow_mut();
        let at = c.len();
        c.extend_from_slice(xs);
        unsafe { &mut *(&mut c[at..] as *mut [u32]) }
    }
}
fn main() {
    let a = Arena { cur: Vec::with_capacity(64).into(), text: String::with_capacity(64).into() };
    let x = a.alloc(&[1, 2, 3]);
    let s = a.text("one");
    let y = a.alloc(&[4]);
    let t = a.text("two!");
    x[0] = 9;
    println!("{:?} {:?} {} {}", x, y, s, t);
    let b = Arena { cur: Vec::with_capacity(64).into(), text: String::with_capacity(64).into() };
    let x = b.alloc2(&[1, 2, 3]);
    let s = b.text2("one");
    let y = b.alloc2(&[4]);
    let t = b.text2("two!");
    x[0] = 9;
    println!("{:?} {:?} {} {}", x, y, s, t);
}
