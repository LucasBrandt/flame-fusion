use std::ops::{AddAssign, ControlFlow};
fn p<T: std::fmt::Debug>(t: T) -> T {
    print!("{t:?} ");
    t
}
struct S {
    v: Vec<i32>,
    s: String,
    c: char,
    b: bool,
    n: u8,
    a: [i32; 3],
}
impl S {
    fn v(&mut self) -> &mut Vec<i32> {
        print!("v() ");
        &mut self.v
    }
    fn s(&mut self) -> &mut String {
        print!("s() ");
        &mut self.s
    }
    fn c(&mut self) -> &mut char {
        print!("c() ");
        &mut self.c
    }
    fn n(&mut self) -> &mut u8 {
        print!("n() ");
        &mut self.n
    }
}
fn main() {
    let mut s = S { v: vec![1, 2, 3], s: "héa".into(), c: 'q', b: false, n: 97, a: [1, 2, 3] };
    println!("{:?}", p(17i32).checked_isqrt());
    println!("{}", p(5u8).is_ascii_control());
    println!("{}", p(2.25f64).fract());
    println!("{:?}", p(0.0f64).sin_cos());
    println!("{:?}", p(0.0f32).sin_cos());
    println!("{}", p('\n').is_ascii_control());
    s.c().make_ascii_uppercase();
    s.n().make_ascii_uppercase();
    s.s().make_ascii_uppercase();
    println!("{} {} {}", s.c, s.n, s.s);
    s.v().extend_from_within(p(1)..);
    println!("{:?}", s.v);
    println!("{:?}", s.v().as_slice().first_chunk::<2>());
    println!("{:?}", s.s().split_at_checked(p(1)));
    println!("{:?}", s.s().split_at_mut_checked(p(1)).map(|x| x.0.len()));
    println!(
        "{:?}",
        {
            print!("mk ");
            1..=3
        }
        .into_inner()
    );
    s.v().insert(p(0), p(9));
    s.n().add_assign(p(1));
    println!("{} {:?}", s.n, s.v);
    println!(
        "{:?}",
        {
            print!("mk ");
            ControlFlow::<i32, i32>::Break(1)
        }
        .break_value()
    );
    println!("{}", (p(5) as f32).max(p(6.0)).min(p(5.5)));
    println!("{}", p(5).clamp(p(1), p(3)));
    println!("{:?}", p(7i32).checked_div(p(0)));
    println!("{}", p(7u32).is_power_of_two());
    println!("{:?}", p(200u8).checked_next_power_of_two());
    println!("{:?} {}", p(-7i32).div_euclid(p(2)), p(-7i32).rem_euclid(p(2)));
    println!("{}", p(7u8).abs_diff(p(9)));
    println!("{} {}", p(7i32).signum(), p(9i32).pow(p(2)));
    println!("{}", p(1u8).rotate_left(p(9)));
    println!("{}", p(2.5f64).round());
    println!("{:?}", p(1.5f64).mul_add(p(2.0), p(1.0)));
    println!("{:?}", p('a').to_digit(p(16)));
    println!("{:?}", p("a,b").split_once(p(',')));
    println!("{}", p("ab").repeat(p(2)));
    println!("{:?}", p(Some(1)).xor(p(None)));
    println!("{:?}", p(Some(1)).zip(p(Some(2))));
    println!("{:?}", p(Some(3)).filter(|x| p(*x) > 1).or(p(Some(4))));
    println!("{:?}", p(vec![1, 2]).iter().rev().chain(&p([3])).copied().collect::<Vec<i32>>());
    println!("{:?}", p(5).cmp(&p(6)).then(p(1).cmp(&p(2))));
    println!("{:?}", p(3).max(p(4)));
    println!("{:?}", std::cmp::max(p(3), p(4)));
    println!("{:?}", p(10u8).saturating_sub(p(20)));
    println!("{:?}", s.a.map(|x| p(x) * 2));
    println!("{:?}", s.a.iter().map(|x| p(*x)).min_by_key(|x| -x));
    println!("{}", p(-3i32).unsigned_abs());
    println!("{:?}", p(u32::MAX).overflowing_mul(p(2)));
    println!("{:?}", p(1i32).checked_shl(p(40)));
    println!("{:?}", p(5usize).next_multiple_of(p(4)));
    println!("{:?}", p(5usize).div_ceil(p(4)));
    println!("{:?}", p(5.5f64).clamp(p(1.0), p(3.0)));
    println!("{:?}", p(1.0f64).total_cmp(&p(2.0)));
    println!("{}", p(0.1f32).to_bits());
    println!("{:?}", p(258u16).to_be_bytes());
    println!("{:?}", u16::from_le_bytes(p([1, 2])));
    println!("{:?}", p(f64::NAN).max(p(1.0)));
    println!("{:?}", p(5i64).ilog2());
    println!("{:?}", p(100u8).ilog10());
    println!("{}", p(true).then(|| p(1)).is_some());
    println!("{:?}", p(true).then_some(p(1)));
    println!("{:?}", p(false).then_some(p(1)));
    println!("{:?}", p(Some(1)).map_or(p(2), |x| p(x + 1)));
    println!("{:?}", p(None::<i32>).unwrap_or(p(2)));
    println!("{:?}", p(Some(1)).is_some_and(|x| p(x) > 0));
    println!("{:?}", p(Ok::<i32, i32>(1)).and(p(Err::<i32, i32>(2))));
    s.b ^= p(true);
    println!("{}", s.b);
}
