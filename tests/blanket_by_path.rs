// `C::shown()` in a generic function, where every C has it by an impl for all, which nobody has to promise.
trait Config {
    const BITS: u32;
}

trait Private: Config {
    const MASK: u32 = (1 << Self::BITS) - 1;
    fn unpack(n: u32) -> u32 {
        n & Self::MASK
    }
    fn shown() -> String {
        format!("{} {:x}", Self::BITS, Self::MASK)
    }
}

impl<C: Config> Private for C {}

struct Small;
struct Large;

impl Config for Small {
    const BITS: u32 = 4;
}

impl Config for Large {
    const BITS: u32 = 12;
}

impl Large {
    #[allow(dead_code)]
    fn shown() -> String {
        String::from("its own")
    }
}

struct Pool<C>(std::marker::PhantomData<C>);

impl<C: Config> Pool<C> {
    fn clear(&self, n: u32) -> String {
        format!("{} {}", C::unpack(n), C::shown())
    }
}

trait Encoding: Sized {
    fn decode(s: &str) -> usize;
    fn twice(s: &str) -> usize {
        Self::decode(s) + Self::decode(s)
    }
}

trait Alphabet {
    const STEP: usize;
}

impl<T: Alphabet> Encoding for T {
    fn decode(s: &str) -> usize {
        s.len() * T::STEP
    }
    fn twice(s: &str) -> usize {
        2 * Self::decode(s) + 1
    }
}

impl Alphabet for Small {
    const STEP: usize = 3;
}

fn main() {
    println!("{}", Pool::<Small>(std::marker::PhantomData).clear(0x1234));
    println!("{}", Pool::<Large>(std::marker::PhantomData).clear(0x1234));
    println!("{} {}", Small::decode("four"), Small::twice("four"));
}
