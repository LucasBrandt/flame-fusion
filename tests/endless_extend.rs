use std::collections::*;
use std::panic::catch_unwind;
fn main() {
    let r = catch_unwind(|| { let mut s: HashSet<u8> = HashSet::new(); s.extend((0u32..).map(|x| x as u8)); }); println!("{}", r.is_err());
    let r = catch_unwind(|| { let s: HashSet<u32> = (0u32..).collect(); s.len() }); println!("{}", r.is_err());
    let r = catch_unwind(|| { let s: HashMap<u32, u8> = (0u32..).map(|x| (x, 0)).collect(); s.len() }); println!("{}", r.is_err());
    let r = catch_unwind(|| { let s: Vec<u32> = std::iter::repeat(1).collect(); s.len() }); println!("{}", r.is_err());
    let r = catch_unwind(|| { let mut s: HashMap<u32, u8> = HashMap::new(); s.extend((0u32..).map(|x| (x, 0))); s.len() }); println!("{}", r.is_err());
    let r = catch_unwind(|| { let s: String = std::iter::repeat('a').collect(); s.len() }); println!("{}", r.is_err());
    let r = catch_unwind(|| { let s: BinaryHeap<u32> = (0u32..).collect(); s.len() }); println!("{}", r.is_err());
}
