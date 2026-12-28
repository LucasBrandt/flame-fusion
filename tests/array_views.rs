fn first(a: &mut [u8; 2]) { a[0] += 100; }
fn main() {
    let mut v = vec![1u8, 2, 3, 4];
    let a: &mut [u8; 2] = (&mut v[1..3]).try_into().unwrap();
    a[0] = 9; a.swap(0, 1);
    first(a);
    println!("{v:?}");
    first((&mut v[2..]).try_into().unwrap());
    first(<&mut [u8; 2]>::try_from(&mut v[..2]).unwrap());
    println!("{v:?} {:?}", <&[u8; 2]>::try_from(&v[..3]).is_err());
    let b: [u8; 4] = v[..].try_into().unwrap(); v[0] = 0; println!("{b:?}");
    let &[x, y] = <&[u8; 2]>::try_from(&v[..2]).unwrap(); println!("{x} {y}");
    let c: &[u8; 2] = v[2..].try_into().unwrap(); println!("{c:?} {} {}", c == &[1, 2], c.map(|x| x / 2).len());
}
