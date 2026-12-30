// Where a statement ends after what a macro was given, std's macros by other names, `cfg_select!` with a `use`.
mod e1 {
    fn f() { println!("f"); }
    pub fn main() { let mut a = 0; () = f(); ((), a) = (f(), 3); (_, ()) = (1, f()); println!("{a}"); [] = [0u8; 0]; }
}

mod e2 {
    macro_rules! st { ($e:expr) => { $e } }
    macro_rules! two { ($e:expr) => { { $e; let v = { $e }; v } } }
    macro_rules! arm { ($e:expr) => { match 1 { 1 => $e + 1, _ => 0 } } }
    macro_rules! min { ($e:expr) => { { $e -1 } } }
    macro_rules! bl { ($e:block) => { { $e -1 } } }
    pub fn main() {
        println!("{}", two!(if true { 1 } else { 2 } + 3));
        println!("{}", two!({ 4 } - { 1 }));
        println!("{}", arm!(5));
        println!("{}", min!(8));
        println!("{}", bl!({ () }));
        let r = { st!({ 5 }) }; println!("{r}");
        println!("{}", two!(unsafe { 4 }.max(9)));
    }
}

mod c1 {
    pub fn main() {
        cfg_select! { unix => { use core::option::Option as O2; fn w() -> O2<u32> { Some(1) } } _ => { fn w() -> Option<u32> { None } } } println!("{:?}", w().is_some());
        use core::option::Option as O3; fn w3() -> O3<u32> { Some(1) } println!("{:?}", w3().is_some());
        { use std::collections::HashMap as M; fn w3() -> M<u32, u32> { M::new() } println!("{:?}", w3().len()); }
        use format_args as f; println!("{}", f!("{}-{}", 1, 2));
        use println as p; p!("x{}", 1);
        use std::vec as v; println!("{:?}", v![1, 2]);
        use std::{format as fo, assert_eq as ae}; ae!(fo!("{}", 1), "1");
        let x: i32 = cfg_select! { windows => 1, _ => 2 }; println!("{x}");
        macro_rules! mm { () => { cfg_select! { unix => { use std::option::Option as Q; } _ => {} } } } mm!(); let q: Q<i32> = None; println!("{:?}", q);
    }
}

fn main() {
    e1::main();
    e2::main();
    c1::main();
}
