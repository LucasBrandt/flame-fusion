// Types within types within types: a constant, a method, a clone, a drop and an iterator for each level. Whatever is found out
// about a type must be found out once, or this takes minutes. And names that are too long to write out are still told apart.
#![recursion_limit = "1000"]
#![allow(dead_code)]
use std::marker::PhantomData;

struct Z;
struct Y;
struct S<T>(PhantomData<T>);

type S5<T> = S<S<S<S<S<T>>>>>;
type S30<T> = S5<S5<S5<S5<S5<S5<T>>>>>>;
type S150<T> = S30<S30<S30<S30<S30<T>>>>>;
type Nested = S150<Z>;
type Other = S150<Y>;
type Longer = S<Nested>;

macro_rules! thirty {
    ($six:ident $inner:expr) => {
        $six!($six!($six!($six!($six!($inner)))))
    };
}

macro_rules! arounds {
    ($x:expr) => {
        Around(Around(Around(Around(Around(Around($x))))))
    };
}

macro_rules! holds {
    ($x:expr) => {
        Holds(Holds(Holds(Holds(Holds(Holds($x, 0), 0), 0), 0), 0), 0)
    };
}

macro_rules! mores {
    ($x:expr) => {
        More(More(More(More(More(More($x))))))
    };
}

trait AsNum {
    const NUM: u32;
    const NAME: &'static str;
    const PAIR: (u32, u32) = (Self::NUM, 1);
    fn num() -> String;
}

impl AsNum for Z {
    const NUM: u32 = 0;
    const NAME: &'static str = "Z";
    fn num() -> String {
        "Z".to_string()
    }
}

impl AsNum for Y {
    const NUM: u32 = 1000;
    const NAME: &'static str = "Y";
    fn num() -> String {
        "Y".to_string()
    }
}

impl<T: AsNum> AsNum for S<T> {
    const NUM: u32 = T::NUM + 1;
    const NAME: &'static str = T::NAME;
    fn num() -> String {
        let mut s = T::num();
        if T::NUM % 50 == 0 {
            s.push_str(&T::NUM.to_string());
        }
        s
    }
}

// Two questions at each level are 2^60 if nobody remembers the answers.
trait Doubles {
    const N: u64;
}

impl Doubles for Z {
    const N: u64 = 1;
}

impl<T: Doubles> Doubles for S<T> {
    const N: u64 = T::N + T::N;
}

// How long a list is depends on a constant that is as deep.
const LEN: usize = <Nested as AsNum>::NUM as usize / 50;
static LIST: [u8; LEN] = [7; LEN];

#[derive(Clone, Debug, PartialEq)]
struct Around<T>(T);

struct Loud(u8);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Holds<T>(T, u8);

struct More<I>(I);

impl<I: Iterator<Item = u64>> Iterator for More<I> {
    type Item = u64;
    fn next(&mut self) -> Option<u64> {
        self.0.next().map(|x| x + 1)
    }
}

fn main() {
    println!("{} {} {}", Nested::NUM, Other::NUM, Longer::NUM);
    println!("{} {}", Nested::NAME, Other::NAME);
    println!("{:?} {:?}", Nested::PAIR, Other::PAIR);
    println!("{}\n{}\n{}", Nested::num(), Other::num(), Longer::num());
    println!("{}", <S30<S30<Z>> as Doubles>::N);
    println!("{:?}", LIST);
    println!("{} {}", std::any::type_name::<Nested>().len(), std::any::type_name::<Nested>() == std::any::type_name::<Other>());

    let a = thirty!(arounds thirty!(arounds thirty!(arounds thirty!(arounds thirty!(arounds vec![1u8])))));
    let b = a.clone();
    println!("{} {}", a == b, format!("{:?}", b).len());

    let loud = thirty!(holds thirty!(holds thirty!(holds thirty!(holds thirty!(holds Loud(3))))));
    println!("{}", std::mem::size_of_val(&loud));
    drop(loud);

    let sum: u64 = thirty!(mores thirty!(mores thirty!(mores thirty!(mores thirty!(mores 0..5u64))))).sum();
    println!("{}", sum);
}
