macro_rules! outer { ($e:expr) => { println!("outer {}", $e) }; }
fn one() {
    macro_rules! m2 { () => { println!("m2") }; }
    m!();
    macro_rules! m { () => { println!("m") }; }
    use m2 as m;
    m!();
}
fn two() {
    mac::m!(1);
    mac::deep::n!();
    { use mac::m; m!(2); }
    { use mac::{m as k, deep::n as j}; k!(3); j!(); }
    mod mac {
        macro_rules! m { ($x:expr) => { println!("mac {}", $x) }; }
        pub(crate) use m;
        pub mod deep { macro_rules! n { () => { println!("deep") }; } pub(crate) use n; }
    }
}
fn three() {
    o!(5);
    use outer as o;
    { use o as p; p!(6); }
    let c = || { q!(); macro_rules! r { () => { println!("r") } } use r as q; };
    c();
}
fn main() { one(); two(); three(); }
