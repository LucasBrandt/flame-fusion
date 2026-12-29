// unwrap() and its kind drop what they did not want.
use std::panic::*;
#[derive(Debug)] struct D(u8); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    set_hook(Box::new(|_| {}));
    let t = |f: fn()| println!("{}", catch_unwind(f).is_err());
    t(|| { Err::<i32, D>(D(1)).unwrap(); }); t(|| { Err::<i32, D>(D(2)).expect("x"); }); t(|| { Ok::<D, i32>(D(3)).unwrap_err(); }); t(|| { Ok::<D, i32>(D(4)).expect_err("e"); });
    t(|| { let r: Result<D, D> = Err(D(5)); let _v = r.unwrap(); }); t(|| { let r: Result<D, D> = Ok(D(6)); let _v = r.unwrap(); });
    t(|| { fn f() -> Result<D, D> { Err(D(7)) } f().unwrap(); }); t(|| { Some(D(8)).filter(|_| panic!()); }); t(|| { Some(D(9)).map(|_d| -> D { panic!() }); }); t(|| { Ok::<D, D>(D(10)).and_then(|_| -> Result<D, D> { panic!() }).ok(); }); t(|| { Some(D(11)).ok_or(D(12)).unwrap(); }); t(|| { None.ok_or(D(12)).unwrap_or_else(|e: D| -> D { let _x = e; panic!() }); }); t(|| { Some(D(13)).unwrap_or(D(14)); }); t(|| { Some(D(15)).zip(Some(D(16))); }); t(|| { Some(D(17)).xor(Some(D(18))); }); t(|| { let mut o = Some(D(19)); o.insert(D(20)); o.replace(D(21)); });
}
