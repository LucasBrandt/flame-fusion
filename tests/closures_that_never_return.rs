use std::any::{type_name, TypeId, Any};
fn r<R>(_: impl FnOnce() -> R) -> &'static str { type_name::<R>() }
fn r2<T, R>(_: impl Fn(T) -> R) -> &'static str { type_name::<R>() }
fn two<R>(_: impl Fn() -> R, _: impl Fn() -> R) -> &'static str { type_name::<R>() }
fn never() -> ! { panic!("n") }
fn some<T>(o: Option<T>, _: impl FnOnce() -> T) -> &'static str { drop(o); type_name::<T>() }
fn id<R: 'static>(_: impl FnOnce() -> R) -> TypeId { TypeId::of::<R>() }
fn size<R>(_: impl FnOnce() -> R) -> usize { std::mem::size_of::<R>() }
struct Keep<F: Fn() -> R, R> { f: F, }
impl<F: Fn() -> R, R> Keep<F, R> { fn name(&self) -> &'static str { type_name::<R>() } fn run(&self) -> R { (self.f)() } }
fn main() {
    println!("{}", r(|| panic!()));
    println!("{}", r(|| { panic!(); }));
    println!("{}", r(|| { panic!() }));
    println!("{}", r(|| never()));
    println!("{}", r(|| loop {}));
    println!("{}", r(|| if true { panic!() } else { never() }));
    println!("{}", r(|| if true { panic!() } else { 3u8 }));
    println!("{}", r(|| if true { panic!() }));
    println!("{}", r(|| match 3 { 1 => panic!(), _ => std::process::exit(1) }));
    println!("{}", r(|| { return 3u8; }));
    println!("{}", r(|| { return; }));
    println!("{}", r(|| { let _x: () = panic!(); }));
    println!("{}", r(|| -> () { panic!() }));
    println!("{}", r(|| -> u8 { panic!() }));
    println!("{}", r(|| todo!()));
    println!("{}", r(|| unreachable!("x {}", 1)));
    println!("{}", r(|| { println!("x"); panic!() }));
    println!("{}", r(|| Some(panic!())));
    println!("{}", r2(|_: u8| panic!()));
    println!("{}", two(|| panic!(), || panic!()));
    println!("{}", two(|| panic!(), || 1u8));
    println!("{}", two(|| 1u8, || panic!()));
    println!("{}", some(None, || panic!()));
    println!("{}", some(Some(1u8), || panic!()));

    println!("{}", r(|| { if true { return 1u8; } panic!() }));
    println!("{:?}", id(|| panic!()) == TypeId::of::<()>());
    println!("{:?}", size(|| panic!()));
    let k = Keep { f: || panic!("k") };
    println!("{}", k.name());
    let e = std::panic::catch_unwind(|| panic!("why")).unwrap_err();
    println!("{:?}", e.downcast_ref::<&str>());
    let e = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { k.run(); })).unwrap_err();
    println!("{:?}", e.downcast_ref::<&str>());
    let v: Vec<u8> = Vec::new();
    println!("{}", v.iter().map(|_| -> u8 { panic!() }).count());
    println!("{}", v.first().copied().map_or_else(|| 3, |_| panic!()));
    let c: Box<dyn Any> = Box::new(5u8);
    println!("{}", c.is::<()>());
    println!("{}", type_name::<fn() -> !>());
}
