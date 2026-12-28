// exit: 101
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::collections::HashMap;
#[derive(Debug, Clone, Default, PartialEq)]
struct Job { name: String, took: Duration, opt: Option<Duration> }
fn total<I: IntoIterator<Item = Duration>>(it: I) -> Duration { it.into_iter().sum() }
fn bump(d: &mut Duration) { *d += Duration::from_millis(1); *d *= 2; }
fn main() {
    for d in [Duration::new(5, 30), Duration::from_millis(2569), Duration::from_micros(1_234_567), Duration::from_nanos(999), Duration::from_nanos(1500), Duration::ZERO, Duration::MAX, Duration::new(1, 999_999_999), Duration::from_nanos(100_000_000), Duration::from_nanos(1_000_001)] {
        println!("{:?} {:.0?} {:.1?} {:.3?} {:>15?}| {:<12.2?}| {:^14.1?}| {:+?} {:*^20?} {:#?} {:015?}", d, d, d, d, d, d, d, d, d, d, d);
    }
    let mut j = Job { name: "a".into(), took: Duration::from_secs(3), ..Default::default() };
    let copy = j.took;
    bump(&mut j.took);
    j.opt = Some(copy);
    if let Some(o) = &mut j.opt { bump(o); }
    println!("{:?} {:?} {:?}", j, copy, j.clone() == j);
    println!("{:?}", total(vec![copy, copy]));
    println!("{:?}", [copy, copy].iter().sum::<Duration>());
    let mut m: HashMap<Duration, u8> = HashMap::new();
    *m.entry(copy).or_insert(0) += 1; *m.entry(Duration::from_millis(3000)).or_insert(0) += 1;
    println!("{:?} {:?}", m, copy.max(Duration::from_secs(9)));
    println!("{:?} {:?} {:?}", Duration::from_secs_f64(2.7), Duration::from_secs_f32(2.7), Duration::try_from_secs_f64(-1.0));
    println!("{:?} {}", Duration::try_from_secs_f64(1e30), Duration::try_from_secs_f64(f64::NAN).unwrap_err());
    println!("{} {} {} {}", copy.as_secs_f64(), copy.as_secs_f32(), copy.as_millis(), copy.subsec_nanos());
    println!("{:?} {:?} {:?}", copy / 7, 3 * copy, copy.mul_f64(1.5));
    println!("{:?} {:?}", copy.checked_sub(Duration::MAX), copy.checked_div(0));
    let t = Instant::now();
    let later = t + Duration::from_secs(1);
    println!("{:?} {:?} {}", later - t, t - later, later > t);
    println!("{}", t.elapsed() < Duration::from_secs(5));
    let s = SystemTime::now();
    println!("{} {:?}", s.duration_since(UNIX_EPOCH).unwrap().as_secs() > 1_600_000_000, (UNIX_EPOCH + Duration::from_millis(1500)));
    let e = UNIX_EPOCH.duration_since(UNIX_EPOCH + Duration::from_secs(1));
    println!("{:?}", e);
    if let Err(e) = e { println!("{} {:?}", e, e.duration()); }
    const TICK: Duration = Duration::from_millis(16);
    static LONG: Duration = Duration::from_secs(60);
    println!("{:?} {:?}", TICK, LONG);
    let mut v = vec![LONG, TICK, copy]; v.sort(); println!("{:?} {:?}", v, v.iter().max());
    let r = std::panic::catch_unwind(|| Duration::from_secs(1) - Duration::from_secs(2));
    println!("{}", r.is_err());
    let _ = Duration::MAX + TICK;
}
