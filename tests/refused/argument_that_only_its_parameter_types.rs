// refused: this constant is too clever to use in a type
struct Level<const N: u8>;

impl<const N: u8> Level<N> {
    fn show(&self) {
        println!("{}", N);
    }
}

// Whether that is a u8, only the declaration of Level says.
const fn in_a_byte<T: Copy>(x: T) -> T {
    if std::mem::size_of::<T>() == 1 { x } else { panic!() }
}

fn main() {
    Level::<{ in_a_byte(5) }>.show();
}
