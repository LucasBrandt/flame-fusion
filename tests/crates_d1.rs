struct Sh<'a> { h: &'a mut &'a mut [i32], n: usize }
fn main() {
    let mut v = vec![1, 2, 3, 4]; let s = &mut v[..]; let t = unsafe { s.get_unchecked_mut(..2) }; t[0] = 9; println!("{:?} {}", t, t.len());
    let u = unsafe { v.get_unchecked(1..) }; println!("{:?} {}", u, unsafe { *v.get_unchecked(1) }); unsafe { *v.get_unchecked_mut(3) += 1 }; println!("{:?}", v);
    let mut sl: &mut [i32] = &mut v; { let x = std::mem::replace(&mut sl, &mut []); sl = unsafe { x.get_unchecked_mut(1..3) }; } sl[0] = 7; println!("{:?}", sl); println!("{:?}", v);
    println!("{} {}", (2.5f64).copysign(-1.0), gen_neg(3.5f64)); println!("{:?}", std::panic::catch_unwind(|| gen_neg(i32::MIN)).is_err());
}
fn gen_neg<T: std::ops::Neg<Output = T>>(t: T) -> T { t.neg() }
