// What is behind a `&mut` counts, not the `&mut`, also inside of lists, options and structs.
#[derive(Debug, PartialEq)]
struct Pair<'a> { n: &'a mut i32, s: &'a mut String }
#[derive(Debug, PartialEq)]
enum One<'a> { Num(&'a mut u8), No }

fn main() {
    let (mut a, mut b, mut c) = (1, 1, 2);
    assert_eq!(&mut a, &mut b);
    assert_eq!(vec![&mut a], vec![&mut b]);
    assert_eq!(Some(&mut a), Some(&mut b));
    assert_eq!((&mut a, 1), (&mut b, 1));
    assert_ne!([&mut a], [&mut c]);
    println!("{} {}", vec![&mut a] == vec![&mut b], vec![&mut a] != vec![&mut c]);
    println!("{} {}", Some(&mut a) == Some(&mut b), (&mut a, 'x') == (&mut c, 'x'));
    let (mut s, mut t) = (String::from("x"), String::from("x"));
    let (p, q) = (Pair { n: &mut a, s: &mut s }, Pair { n: &mut b, s: &mut t });
    assert_eq!(p, q);
    println!("{}", p == q);
    let (mut x, mut y) = (3u8, 3u8);
    assert_eq!(One::Num(&mut x), One::Num(&mut y));
    println!("{} {}", One::Num(&mut x) == One::Num(&mut y), One::Num(&mut x) == One::No);
    println!("{}", std::panic::catch_unwind(|| { let (mut a, mut b) = (1, 2); assert_eq!([&mut a], [&mut b]) }).is_err());
}
