fn named() {
    let mut a = [None, Some(1)];
    for s in a.iter_mut() { match s { Some(b) => *b += 1, s @ None => *s = Some(0) } }
    println!("{a:?}");
    for s in a.iter_mut() { match s { x @ Some(0) => *x = None, x @ (Some(3) | None) => *x = Some(8), x => *x = Some(9) } }
    println!("{a:?}");
    let mut n = 5; match &mut n { m @ 1..=5 => *m += 1, _ => {} } println!("{n}");
    let mut o = Some(3); if let r @ Some(_) = &mut o { *r = None } println!("{o:?}");
    let mut o = Some(3); if let r @ &mut Some(_) = &mut o { *r = None } println!("{o:?}");
}
fn rest() {
    let mut a = [None, Some(1), Some(7)];
    for s in a.iter_mut() { match s { Some(b) if *b < 5 => *b += 1, x => *x = Some(0) } }
    println!("{a:?}");
    let s = &mut a[0]; match s { None => {} x => { *x = None; } } println!("{a:?}");
    if let Some(x) = a.iter_mut().next() { match x { Some(_) => {} n => *n = Some(3) } } println!("{a:?}");
}
fn main() {
    named();
    rest();
}
