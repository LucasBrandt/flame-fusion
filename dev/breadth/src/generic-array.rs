//# generic-array = "1"
use generic_array::{arr, functional::FunctionalSequence, sequence::{Concat, GenericSequence, Lengthen, Split}, typenum::{U2, U3, U5}, ArrayLength, GenericArray};
struct Foo<N: ArrayLength> {
    data: GenericArray<i32, N>,
}
fn main() {
    let foo = Foo::<U5> { data: GenericArray::generate(|i| i as i32 * 2) };
    println!("{:?} {}", foo.data, foo.data.len());
    let a = arr![1, 2, 3];
    println!("{:?}", a.map(|x| x + 1).zip(arr![10, 20, 30], |x, y| x * y));
    let (l, r): (GenericArray<i32, U2>, GenericArray<i32, U3>) = foo.data.split();
    println!("{l:?} {r:?} {:?}", l.concat(r).append(7));
    println!("{:x}", arr![1u8, 0xab, 3]);
    println!("{:?}", GenericArray::<u8, U3>::from_slice(&[1, 2, 3]));
}
