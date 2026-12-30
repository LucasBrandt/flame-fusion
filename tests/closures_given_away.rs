struct D(i32); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let d = D(1); let f = move |x: i32| { let _d = &d; x }; println!("{:?}", Some(1).map(f)); println!("x");
    let d = D(2); let f = move |x: i32| { let _d = &d; x }; println!("{:?}", [1, 2].into_iter().map(f).collect::<Vec<_>>()); println!("x");
    let d = D(3); let f = move |x: &i32| { let _d = &d; *x }; let mut v = vec![2, 1]; v.sort_by_key(f); println!("x");
    let d = D(4); let f = move |x: char| { let _d = &d; x == ',' }; println!("{:?}", "a,b".split(f).collect::<Vec<_>>()); println!("x");
    let d = D(5); let f = move |x: char| { let _d = &d; x == ',' }; println!("{:?}", "a,b".find(&f)); println!("{:?}", "a,b".find(f)); println!("x");
    let d = D(6); let f = move |x: i32| { let _d = &d; x }; println!("{:?}", Some(1).map(&f)); let mut it = [1, 2].iter().copied().map(&f); println!("{:?}", it.next()); drop(it); println!("x"); let g = f; println!("{:?}", None.map(g)); println!("y");
    let d = D(7); let f: Box<dyn Fn(i32) -> i32> = Box::new(move |x: i32| { let _d = &d; x }); println!("{:?}", Some(1).map(f)); println!("x");
    let d = D(8); let s = "a,b".to_string(); let mut it = s.split(move |c: char| { let _d = &d; c == ',' }); println!("{:?}", it.next()); println!("x"); drop(it); println!("y");
    let d = D(9); let v = [1, 2, 1]; let mut it = v.split(move |c| { let _d = &d; *c == 2 }); println!("{:?}", it.next()); println!("x"); drop(it); println!("y");
    let d = D(10); let (a, b) = "a,b".split_once(move |c: char| { let _d = &d; c == ',' }).unwrap(); println!("{a} {b}");
    let d = D(11); println!("{:?}", "a,b,c".splitn(2, move |c: char| { let _d = &d; c == ',' }).map(|s| s.len()).collect::<Vec<_>>()); println!("x");
    let d = D(12); for x in "a,b,c".rsplit(move |c: char| { let _d = &d; c == ',' }) { println!("{x}"); } println!("x");
    let d = D(13); println!("{}", "a,b,c".contains(move |c: char| { let _d = &d; c == ',' })); println!("{}", "a,b".replace(',', "x"));
    let d = D(14); println!("{}", "a,b,c".replace(move |c: char| { let _d = &d; c == ',' }, "-"));
}
