use std::rc::Rc;
use store::{Deferred, Text};

#[marks::main(flavor = "current")]
async fn main() {
    println!("{}", announced());
    let name = Rc::new(String::from("kept"));
    let numbers = [1u64, 2, 3, 4, 5];
    let copy = name.clone();
    let list = vec![
        Deferred::new(|| println!("nothing")),
        Deferred::new(move || println!("{copy}")),
        Deferred::new(move || println!("{}", numbers.iter().sum::<u64>())),
    ];
    println!("{}", Rc::strong_count(&name));
    list.into_iter().for_each(Deferred::call);
    println!("{} {:?}", Rc::strong_count(&name), store::about());
    println!("{}", std::fs::File::open("/dev/null").unwrap().text());
}
