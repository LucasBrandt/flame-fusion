struct Meta { name: &'static str, level: Lv, id: Id } #[derive(Clone, Copy)] struct Lv(u8);
struct Id(&'static dyn Site_); trait Site_: Sync { fn meta(&self) -> &'static Meta; fn set(&self, n: usize); }
impl Meta { const fn new(name: &'static str, level: Lv, id: Id) -> Meta { Meta { name, level, id } } }
struct Site { hits: std::sync::atomic::AtomicUsize, meta: &'static Meta }
impl Site { const fn new(meta: &'static Meta) -> Site { Site { hits: std::sync::atomic::AtomicUsize::new(START), meta } } }
impl Site_ for Site { fn meta(&self) -> &'static Meta { self.meta } fn set(&self, n: usize) { self.hits.fetch_add(n, std::sync::atomic::Ordering::SeqCst); } }
fn site(n: usize) -> &'static Site {
    static META: Meta = { Meta::new("event", Lv(3), Id(&CALL)) };
    static CALL: Site = Site::new(&META);
    CALL.set(n); &CALL
}
fn main() { let s = site(2); META2.id.0.set(4); site(3); println!("{} {} {:?} {}", s.meta().name, s.meta().level.0, s.hits, std::ptr::eq(s.meta().id.0 as *const dyn Site_ as *const (), s as *const Site as *const ())); println!("{} {:?}", META2.id.0.meta().name, CALL2.hits); }
static META2: Meta = Meta::new("two", Lv(1), Id(&CALL2)); static CALL2: Site = Site::new(&META2);
const START: usize = 0;
