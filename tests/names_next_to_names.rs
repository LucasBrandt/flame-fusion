// Types next to constants and types of other modules with their name, fields and functions called like what Ruby
// or its objects have already.
#![allow(warnings)]

mod v1 {
#[derive(Debug, Clone, PartialEq)] pub struct X { pub hash: i32 }
pub fn main() { println!("{:?}", X { hash: 1 }); println!("{:?}", m::X(1)); println!("{:?}", Signal); println!("{:?}", m::Signal { a: 1 }); }
mod m { #[derive(Debug)] pub struct X(pub i32); #[derive(Debug)] pub struct Signal { pub a: i32 } }
#[derive(Debug)] struct Signal;
}

mod v2 {
#[derive(Debug)] pub struct X { a: i32 }
const FOO: i32 = 1;
pub fn main() { println!("{:?}", X { a: 1 }); println!("{}", m::X); println!("{}", FOO); println!("{}", std::any::type_name::<X>()); println!("{}", X::f()); }
impl X { fn f() -> &'static str { "f" } }
mod m { pub const X: i32 = 5; }
}

mod v3 {
struct A { initialize: i32, allocate: i32, inherited: i32, method_missing: i32, respond_to_missing: i32, deconstruct: i32, instance_variable_defined: i32, binding: i32, fork: i32, trap: i32, exit: i32, p: i32, gets: i32, open: i32, format: i32, rand: i32, load: i32, loop_: i32, sleep: i32, test: i32, warn: i32, abort: i32, system: i32, initialize_copy: i32, initialize_dup: i32, initialize_clone: i32, replace: i32, dup: i32, srand: i32, eval: i32, order_key: i32 }
pub fn main() { let x = A { initialize: 1, allocate: 2, inherited: 3, method_missing: 4, respond_to_missing: 5, deconstruct: 6, instance_variable_defined: 7, binding: 8, fork: 9, trap: 10, exit: 11, p: 12, gets: 13, open: 14, format: 15, rand: 16, load: 17, loop_: 18, sleep: 19, test: 20, warn: 21, abort: 22, system: 23, initialize_copy: 24, initialize_dup: 25, initialize_clone: 26, replace: 27, dup: 28, srand: 29, eval: 30, order_key: 31 };
 println!("{}", x.initialize + x.allocate * 2 + x.inherited + x.method_missing + x.respond_to_missing + x.deconstruct); println!("{} {} {} {}", x.instance_variable_defined, x.binding, x.fork, x.trap); println!("{} {} {} {} {} {}", x.exit, x.p, x.gets, x.open, x.format, x.rand); println!("{} {} {} {} {} {} {}", x.load, x.loop_, x.sleep, x.test, x.warn, x.abort, x.system); println!("{} {} {} {} {} {} {} {}", x.initialize_copy, x.initialize_dup, x.initialize_clone, x.replace, x.dup, x.srand, x.eval, x.order_key); }
}

mod v4 {
fn _1(_2: i32) -> i32 { let _3 = _2 + 1; _3 } fn elsif(elsif: i32) -> i32 { let f = |elsif: i32| elsif + 1; f(elsif) } struct Q; impl Q { fn _1(&self) -> i32 { 5 } fn elsif() -> i32 { 6 } }
pub fn main() { println!("{} {} {} {}", _1(1), elsif(2), Q._1(), Q::elsif()); let _1 = 7; println!("{}", _1); }
}

fn main() {
    v1::main();
    v2::main();
    v3::main();
    v4::main();
}
