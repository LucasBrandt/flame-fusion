// What std's own functions say when they panic, and where: here if they are #[track_caller], else in std.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::collections::*;
use std::cell::*;
fn t<T>(name: &str, f: impl FnOnce() -> T) {
    eprint!("{name}: ");
    let _ = catch_unwind(AssertUnwindSafe(f));
}
fn id<T>(x: T) -> T { x }
#[track_caller]
fn tracked(x: i32) -> i32 { if x > 0 { panic!("tracked") } else { x } }
macro_rules! m { ($e:expr) => { $e.unwrap() } }
macro_rules! p { () => { panic!("in macro") } }
fn main() {
    t("add", || id(i32::MAX) + id(1));
    t("refadd", || &id(i32::MAX) + &id(1));
    t("addassign", || { let mut x = id(255u8); x += id(1); x });
    t("neg", || -id(i32::MIN));
    t("div", || 1 / id(0));
    t("divref", || &1 / &id(0));
    t("shl", || 1i32 << id(40));
    t("sum", || id(vec![i32::MAX, 1]).iter().sum::<i32>());
    t("product", || id(vec![i32::MAX, 2]).into_iter().product::<i32>());
    t("pow", || id(10i32).pow(20));
    t("abs", || id(i32::MIN).abs());
    t("rem_euclid", || id(1i32).rem_euclid(id(0)));
    t("isqrt", || id(-1i32).isqrt());
    t("ilog2", || id(0u32).ilog2());
    t("div_ceil", || id(1u32).div_ceil(id(0)));
    t("next_power", || id(200u8).next_power_of_two());
    t("clamp", || id(1).clamp(3, 2));
    t("fclamp", || id(1.0f64).clamp(3.0, 2.0));
    t("vecidx", || id(vec![1])[id(3)]);
    t("arridx", || { let a = [1, 2]; a[id(3)] });
    t("vecslice", || id(vec![1])[id(3)..].len());
    t("strslice", || id("héllo")[..2].len());
    t("strslice2", || id("héllo")[4..2].len());
    t("stringslice", || id("héllo".to_string())[..2].len());
    t("hmidx", || id(HashMap::<i32, i32>::new())[&1]);
    t("btidx", || id(BTreeMap::<i32, i32>::new())[&1]);
    t("vdidx", || id(VecDeque::<i32>::new())[1]);
    t("unwrap", || id(None::<i32>).unwrap());
    t("expect", || id(Err::<i32, _>("x")).expect("boo"));
    t("borrow", || { let c = RefCell::new(1); let _a = c.borrow_mut(); let _b = c.borrow_mut(); });
    t("borrow2", || { let c = RefCell::new(1); let _a = c.borrow_mut(); let _b = c.borrow(); });
    t("replace", || { let c = RefCell::new(1); let _a = c.borrow_mut(); c.replace(3) });
    t("refclone", || { let c = RefCell::new(1); let _a = c.borrow_mut(); c.clone() });
    t("refeq", || { let c = RefCell::new(1); let _a = c.borrow_mut(); c == c });
    t("step_by", || (0..3).step_by(id(0)).count());
    t("chunks", || id(vec![1]).chunks(id(0)).count());
    t("windows", || id(vec![1]).windows(id(0)).count());
    t("remove", || id(vec![1]).remove(3));
    t("insert", || id(vec![1]).insert(3, 1));
    t("swap_remove", || id(vec![1]).swap_remove(3));
    t("swap", || id(vec![1]).swap(3, 0));
    t("split_off", || id(vec![1]).split_off(3));
    t("drain", || id(vec![1]).drain(3..).count());
    t("split_at", || id(vec![1]).split_at(3).0.len());
    t("copy_from_slice", || id(vec![1]).copy_from_slice(&[1, 2]));
    t("rotate", || id(vec![1]).rotate_left(3));
    t("strsplit_at", || id("é").split_at(1).0.len());
    t("string remove", || id("é".to_string()).remove(5));
    t("string insert", || id("é".to_string()).insert(1, 'c'));
    t("string trunc", || id("é".to_string()).truncate(1));
    t("vdremove", || id(VecDeque::<i32>::new()).insert(4, 1));
    t("vdswap", || id(VecDeque::<i32>::new()).swap(4, 1));
    t("repeat", || id("abc").repeat(id(usize::MAX)));
    t("to_digit", || id('a').to_digit(40));
    t("from_digit", || char::from_digit(1, 40));
    t("radix", || i32::from_str_radix("1", 40));
    t("btrange", || id(BTreeMap::<i32, i32>::new()).range(3..1).count());
    t("tracked", || tracked(1));
    t("tracked map", || id(vec![1]).into_iter().map(tracked).count());
    t("tracked ptr", || { let f: fn(i32) -> i32 = id(tracked); f(1) });
    t("tracked closure", || id(vec![1]).into_iter().map(|x| tracked(x)).count());
    t("unwrap fn", || id(vec![None::<i32>]).into_iter().map(Option::unwrap).count());
    t("macro", || m!(id(None::<i32>)));
    t("macro2", || p!());
    t("assert", || assert!(id(1) == 2));
    t("assert_eq", || assert_eq!(id(1), 2, "with {}", 3));
    t("unreachable", || unreachable!());
    t("todo", || todo!());
    t("collect", || (0..id(3)).map(|x| 5 / x).collect::<Vec<_>>());
    t("sort", || id(vec![1, 2]).sort_by_key(|x| 1 / (x - 1)));
    t("sort_by", || id(vec![1.0, f64::NAN]).sort_by(|a, b| a.partial_cmp(b).unwrap()));
    t("array try", || { let a: [i32; 2] = id(vec![1]).try_into().unwrap(); a[0] });
    t("panic_any", || std::panic::panic_any(3));
    t("cell oncecell", || { let c = OnceCell::new(); c.set(1).unwrap(); c.set(2).unwrap() });
    t("reent", || { let c = OnceCell::new(); *c.get_or_init(|| { *c.get_or_init(|| 1) }) });
    t("dur", || std::time::Duration::from_secs(1) - std::time::Duration::from_secs(2));
    t("write", || { struct D; impl std::fmt::Display for D { fn fmt(&self, _: &mut std::fmt::Formatter) -> std::fmt::Result { Err(std::fmt::Error) } } D.to_string() });
    t("writef", || { struct D; impl std::fmt::Display for D { fn fmt(&self, _: &mut std::fmt::Formatter) -> std::fmt::Result { Err(std::fmt::Error) } } format!("{}", D) });
    t("enumsum", || id(vec![200u8, 100]).iter().fold(0u8, |a, b| a + b));
    t("select_nth", || { id(vec![1]).select_nth_unstable(4); });
    t("copy_within", || id(vec![1]).copy_within(3.., 0));
    t("chunks_exact", || id(vec![1]).chunks_exact(0).count());
    t("thread", || std::thread::scope(|s| { s.spawn(|| panic!("in scope")); }));
    t("join", || std::thread::spawn(|| { panic!("t") }).join().unwrap());
    t("named", || std::thread::Builder::new().name("bob".into()).spawn(|| { panic!("t") }).unwrap().join());
    t("mpsc", || { let (a, b) = std::sync::mpsc::channel::<i32>(); drop(b); a.send(1).unwrap() });
    t("resume", || std::panic::resume_unwind(Box::new(1)));
}
