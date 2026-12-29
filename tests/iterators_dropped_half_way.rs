// In which order iterators drop what they hold, also when one of the destructors panics.
struct D(u32); impl Drop for D { fn drop(&mut self) { print!("[{}]", self.0); if self.0 % 10 == 7 && !std::thread::panicking() { panic!() } } }
fn v(a: u32, n: u32) -> std::vec::IntoIter<D> { (a..a + n).map(D).collect::<Vec<_>>().into_iter() }
fn t(s: &str, f: impl FnOnce()) { let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).is_err(); println!(" {} {}", s, e); }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for b in [10, 15] {
        t("flatten", || { let mut i = vec![v(b, 4), v(b + 10, 3), v(b + 20, 3)].into_iter().flatten(); i.next(); i.next_back(); });
        t("flat_map", || { let mut i = (0..3).flat_map(|k| v(b + 10 * k, 4)); i.next(); });
        t("peekable", || { let mut i = v(b, 4).peekable(); i.next(); i.peek(); });
        t("zip", || { let mut i = v(b, 4).zip(v(b + 10, 4)); i.next(); });
        t("chain", || { let mut i = v(b, 4).chain(v(b + 10, 4)); i.next(); i.next_back(); });
        t("skip", || { let mut i = v(b, 6).skip(2); i.next(); });
        t("take", || { let mut i = v(b, 6).take(2); i.next(); });
        t("step", || { let mut i = v(b, 6).step_by(2); i.next(); i.next(); });
        t("filter", || { let mut i = v(b, 6).filter(|d| d.0 % 2 == 0); i.next(); i.next(); });
        t("scan", || { let d = D(99); let mut i = v(b, 3).scan(D(98), move |_, x| { let _ = &d; Some(x) }); i.next(); });
        t("fuse", || { let mut i = v(b, 3).fuse(); i.next(); });
        t("inspect", || { let d = D(99); let mut i = v(b, 3).inspect(move |_| { let _ = &d; }); i.next(); });
        t("chunks", || { let i = v(b, 3).map(|d| d).rev(); let x: Vec<D> = i.collect(); drop(x); });
        t("cmp", || { println!("{}", v(b, 3).map(|d| d.0).eq(v(b, 4).map(|d| d.0))); });
        t("last", || { v(b, 4).last(); }); t("nth", || { v(b, 5).nth(2); }); t("max", || { v(b, 4).max_by_key(|d| d.0 % 3); }); t("reduce", || { v(b, 4).reduce(|a, _| a); }); t("partition", || { let _ = v(b, 4).partition::<Vec<_>, _>(|d| d.0 % 2 == 0); });
        t("unzip", || { let (_a, _b): (Vec<D>, Vec<D>) = v(b, 3).map(|d| { let k = d.0; (d, D(k + 50)) }).unzip(); }); t("find", || { v(b, 4).find(|d| d.0 % 3 == 1); }); t("position", || { v(b, 4).position(|d| d.0 % 3 == 1); });
    }
}
