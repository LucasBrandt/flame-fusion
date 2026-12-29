// Ways for a macro to be known by a name, as crates use them.
mod helpers {
    macro_rules! double {
        ($e:expr) => {
            $e * 2
        };
    }
    macro_rules! triple {
        ($e:expr) => {
            $e * 3
        };
    }
    pub(crate) use {double, triple as thrice};
}
mod lifted {
    #![macro_use]
    macro_rules! wrap {
        ($name:ident, $inner:ty) => {
            impl $name {
                fn inner(self) -> $inner {
                    self.0
                }
            }
        };
    }
}
mod sync {
    pub(super) use std::thread_local;
}
#[macro_use]
mod cfgs {
    #[macro_export]
    macro_rules! has_64 {
        ($($t:tt)*) => { $($t)* };
    }
    mod check {
        crate::has_ptr! { pub type Ptr = u64; }
        pub const SIZE: usize = size_of::<Ptr>();
    }
    pub fn size() -> usize {
        check::SIZE
    }
}
pub use self::has_64 as has_ptr;
macro_rules! local {
    ($($t:tt)+) => { ::std::thread_local! { $($t)+ } };
}
local! {
    static COUNT: std::cell::Cell<i32> = const { std::cell::Cell::new(1) };
}
struct Ordinal(u16);
wrap!(Ordinal, u16);
fn next() -> i32 {
    crate::sync::thread_local! {
        /// How often.
        static CALLS: std::cell::RefCell<Vec<i32>> = std::cell::RefCell::new(vec![5]);
    }
    CALLS.with(|c| {
        let n = c.borrow().len() as i32;
        c.borrow_mut().push(n);
        c.borrow().iter().sum()
    })
}
fn main() {
    println!("{} {}", helpers::double!(4), helpers::thrice!(4));
    println!("{} {}", Ordinal(7).inner(), cfgs::size());
    COUNT.with(|c| c.set(c.get() + 1));
    println!("{} {} {}", COUNT.get(), next(), next());
    println!("{}", wrapped());
}
fn wrapped() -> i32 {
    use helpers::thrice;
    thrice!(thrice!(1))
}
