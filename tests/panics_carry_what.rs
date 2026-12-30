// Whether a panic carries a &str or a String: whatever needs no formatting is a &str, and a literal in the arguments needs none.
// A writer sees such a literal as part of the text around it, too.
#![allow(warnings)]
use std::panic::catch_unwind;
fn k(f: impl FnOnce() + std::panic::UnwindSafe) { let e = catch_unwind(f).unwrap_err(); println!("{:?} {:?}", e.downcast_ref::<String>(), e.downcast_ref::<&str>()); }
fn main() { let n = std::hint::black_box(2);
k(|| unreachable!("x")); k(|| unreachable!()); k(|| todo!("x")); k(|| unimplemented!("x {}", 5)); k(|| panic!("{}", "text")); k(|| panic!("n {}", 5000)); k(|| panic!("n {}", "x"));
k(|| { let c = std::cell::RefCell::new(1); let a = c.borrow_mut(); let b = c.borrow_mut(); });
k(|| { let c = std::cell::RefCell::new(1); let a = c.borrow_mut(); let b = c.borrow(); });
k(|| { let v: Vec<u8> = Vec::with_capacity(usize::MAX); });
k(|| { let v = vec![1]; v.chunks(n - 2); }); k(|| { 'c'.to_digit(40); }); k(|| assert!(n == 3, "a {}", 1)); k(|| assert!(n == 3, "a {}", 1000)); k(|| assert!(n == 3, "a {}", 0x10)); k(|| panic!("n {}", 1_000)); k(|| panic!("n {} ", 1u8)); k(|| panic!("n {}", true)); k(|| panic!("n {}{}", &5, 0b11u64)); println!("{} {} {} {:?} {}", 0xffu8, 1_0f32, 1f32, 7, &"a\n");
k(|| { let mut v = vec![1]; v.rotate_left(n as usize); }); k(|| { "häu".split_at(2); }); k(|| { "häu".to_string().truncate(2); }); k(|| { "häu".to_string().remove(9); }); k(|| { std::collections::HashMap::<i32, i32>::new()[&1]; });
k(|| { [1u8, 2, 3][..].iter().step_by(n as usize - 2); }); k(|| { std::time::Duration::from_secs(n as u64) - std::time::Duration::from_secs(5); }); k(|| { let mut v = vec![1]; v.drain(3..); }); k(|| { 5u32.checked_ilog2().map(|_| 0u32.ilog2()); });
k(|| { std::collections::VecDeque::from([1])[n as usize]; }); k(|| { std::collections::VecDeque::from([1]).swap(0, 5); });
    struct Pieces;
    impl std::fmt::Write for Pieces {
        fn write_str(&mut self, s: &str) -> std::fmt::Result {
            print!("[{s}]");
            Ok(())
        }
    }
    use std::fmt::Write;
    write!(Pieces, "a {} b {} c {} d {n} e {}", 1000007, 0xff_u8, &5, 1.5).unwrap();
    println!("{:?} {:?}", format_args!("{} {}", 300, "x").as_str(), format_args!("{:>3}", 5).as_str());
}
