// collect() from the iterator of a Vec leaves the items where they were, if std does.
struct D(u32); impl Drop for D { fn drop(&mut self) { print!("[{}]", self.0); } }
fn main() {
    let v = vec![1usize, 2, 3, 4, 5, 6]; let p = v.as_ptr(); let w: Vec<usize> = v.into_iter().map(|x| x * 2).filter(|x| x % 3 != 0).collect(); println!("{:?} {}", w, w.as_ptr() == p);
    let v = vec![1usize, 2, 3, 4, 5, 6]; let p = v.as_ptr(); let mut i = v.into_iter(); i.next(); let w: Vec<usize> = i.collect(); println!("{:?} {}", w, w.as_ptr() == p);
    let v = vec![1u32; 6]; let p = v.as_ptr(); let mut i = v.into_iter(); for _ in 0..5 { i.next(); } let w: Vec<u32> = i.collect(); println!("{:?} {}", w, w.as_ptr() == p);
    let v = vec![1u32, 2, 3]; let p = v.as_ptr() as usize; let w: Vec<i32> = v.into_iter().map(|x| -(x as i32)).collect(); println!("{:?} {}", w, w.as_ptr() as usize == p);
    let v = vec![1u32, 2, 3]; let p = v.as_ptr() as usize; let w: Vec<u64> = v.into_iter().map(|x| x as u64).collect(); println!("{:?} {}", w, w.as_ptr() as usize == p);
    let v: Vec<D> = (0..4).map(D).collect(); let p = v.as_ptr(); let w: Vec<D> = v.into_iter().skip(1).take(2).collect(); println!("{} {}", w.len(), w.as_ptr() == p); drop(w); println!();
    let v = vec![String::from("a"), String::from("b")]; let p = v.as_ptr(); let w = v.into_iter().rev().collect::<Vec<_>>(); println!("{:?} {}", w, w.as_ptr() == p);
    let v = vec![1, 2, 3]; let p = v.as_ptr(); let c = v.clone(); let w: Vec<i32> = v.into_iter().collect(); println!("{:?} {} {:?} {}", w, w.as_ptr() == p, c, c.as_ptr() == p);
    let b: Box<[i32]> = vec![1, 2].into_boxed_slice(); let p = b.as_ptr(); let v = b.into_vec(); println!("{}", v.as_ptr() == p); let d = std::collections::VecDeque::from(v); let v: Vec<i32> = d.into(); println!("{}", v.as_ptr() == p);
}
