// Types without values in memory: `!` in enums, unions and behind pointers.
use std::convert::Infallible;
use std::mem::{size_of, transmute};
#[derive(Clone, Copy, Debug)]
enum Either<T, U> { Left(T), Right(U) }
#[derive(Clone, Copy, Debug)]
enum Three<T, U> { No(U), Pair(T, T), #[allow(dead_code)] Half(T, U) }
enum Void {}
union Maybe<T: Copy> { none: (), some: T }
#[derive(Clone, Copy)]
enum OnlyNever { #[allow(dead_code)] A(!) }
union U { u: (), e: OnlyNever }
fn main() {
    let n = 7u32;
    unsafe {
        let a: Either<&u32, !> = transmute(&n);
        let b: Either<!, &u32> = transmute(&n);
        let c: Either<Infallible, u32> = transmute(9u32);
        println!("{:?} {:?} {:?}", a, b, c);
        let p = &c as *const _ as *const u32;
        println!("{}", *p);
        let t = Three::<u16, !>::Pair(3, 4);
        println!("{:?} {}", t, size_of::<Three<u16, !>>());
        let mut t2 = Three::<u16, Infallible>::Pair(1, 2);
        *(&mut t2 as *mut _ as *mut u8) = 1;
        println!("{:?}", t2);
        println!("{} {} {}", size_of::<Either<!, !>>(), size_of::<Option<!>>(), size_of::<Either<u8, Void>>());
        let x: Maybe<!> = Maybe { none: () };
        match x.some { _ => {} }
        let _ = x.some;
        let q = std::ptr::without_provenance::<!>(0x40);
        let _ = *q;
        match *q { _ => {} }
        println!("{}", q.addr());
        let OnlyNever::A(ref _a) = &(&U { u: () }).e;
        let r: Result<u8, !> = transmute(5u8);
        let Ok(v) = r;
        println!("{v} {}", size_of::<Result<u8, !>>());
    }
}
