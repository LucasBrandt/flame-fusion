use std::sync::Once;
static START: Once = Once::new();
fn main() {
    for _ in 0..3 { START.call_once(|| println!("once")); }
    println!("{}", START.is_completed());
    static BAD: Once = Once::new();
    let r = std::panic::catch_unwind(|| BAD.call_once(|| panic!("no")));
    println!("{} {}", r.is_err(), BAD.is_completed());
    println!("{}", std::panic::catch_unwind(|| BAD.call_once(|| {})).is_err());
    BAD.call_once_force(|s| println!("{}", s.is_poisoned()));
    BAD.call_once(|| println!("never"));
    println!("{}", BAD.is_completed());
}
