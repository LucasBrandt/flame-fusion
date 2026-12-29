fn first<T: Clone + std::fmt::Debug>(items: impl Into<Vec<T>>) -> T { let v = items.into(); v[0].clone() }
fn main() {
    println!("{:?}", first([Some(1), None]));
    println!("{:?}", first(&[1, 2]));
    println!("{:?}", first(&mut [1, 2]));
    println!("{:?}", first(&[Some(1), None]));
    println!("{:?}", first(&vec!["a"][..]));
    println!("{:?}", first(&vec![Some('x')][..]));
}
