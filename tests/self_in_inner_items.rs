// `Self(..)` reaches into the items inside of a method.
#[derive(Debug)]
struct S0(usize);
#[derive(Debug)]
struct Other(u8);
impl S0 {
    fn foo() -> usize {
        const C: S0 = Self(4);
        static D: S0 = Self(6);
        fn bar(x: S0) -> S0 {
            let Self(y) = x;
            struct Inner(i32);
            impl Inner { fn make() -> Self { fn deep() -> Inner { Self(7) } Self(deep().0 + 1) } }
            println!("{}", Inner::make().0);
            Self(y + 1)
        }
        impl Other { fn new() -> Self { Self(9) } }
        println!("{:?} {:?}", Other::new(), Some(3).map(Self));
        C.0 + bar(Self(5)).0 + D.0
    }
}
fn main() { println!("{}", S0::foo()); }
