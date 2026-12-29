fn show(x: &mut i32) { println!("{:?} {:?}", x, &mut 5); } fn main() { show(&mut 4); println!("{:?} {:?}", &mut &mut 3, std::cell::Cell::new(2)); }
