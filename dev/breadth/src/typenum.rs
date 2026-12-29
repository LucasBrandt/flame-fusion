//# typenum = "1"
use typenum::{assert_type_eq, op, Exp, Integer, Prod, Sum, Unsigned, N4, P3, P4, U10, U2, U3, U5, U7};
use std::ops::Add;
type X = <P3 as Add<P4>>::Output;
fn main() {
    println!("{}", <X as Integer>::to_i32());
    println!("{} {} {}", Sum::<U3, U7>::USIZE, Prod::<U5, U10>::to_u64(), Exp::<U2, U10>::to_u32());
    println!("{}", <op!(N4 * P3 + P4)>::to_i64());
    assert_type_eq!(Sum<U3, U7>, U10);
    println!("{:?} {:?}", U5::new(), P3::new() + P4::new());
}
