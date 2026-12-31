// exit: 134
extern "C" fn keeps() { std::panic::panic_any(5u8); }
fn main() {
    std::panic::set_hook(Box::new(|i| println!("hook {:?} {:?}", i.payload().downcast_ref::<&str>(), i.location().map(|l| (l.line(), l.column())))));
    std::thread::spawn(|| keeps()).join().unwrap();
    println!("not here");
}
