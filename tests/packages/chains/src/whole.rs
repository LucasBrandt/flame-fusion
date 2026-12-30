// Whole values with a name and a pattern, behind a `&mut` too; loops that are left early.
#[derive(Debug)] struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
pub fn run() {
    let mut v = Some(D(1)); let r = match &mut v { x => {} }; println!("{r:?}");
    let r = match &mut v { _x => {} }; println!("{r:?}"); let r = match v { ref x => {} }; println!("{r:?}");
    let r = match 5 { x => {} }; println!("{r:?}"); let r = match &v { x => { let y = 3; } }; println!("{r:?}");
    let mut v: u8 = 50; let (x @ (0 | _)) = &mut v else { return; }; *x += 1; println!("{x}"); println!("{v}");
    if let x @ 1..=99 = &mut v { *x += 1; println!("{x}"); } println!("{v}");
    match &mut v { x @ (3 | 52) => { *x = 9; } _ => {} } println!("{v}");
    let mut o = Some(4); if let Some(x @ (1 | 4)) = &mut o { *x += 5; } println!("{o:?}"); if let x @ Some(_) = &mut o { *x = None; } println!("{o:?}");
    let mut t = (1, 'c'); let (a @ 1.., b @ 'c') = &mut t else { return }; *a = 7; *b = 'd'; println!("{t:?}");
    let mut e = 5; let y @ 5 = &mut e else { return }; *y = 6; println!("{e}"); while let z @ 0..9 = &mut e { *z += 1; } println!("{e}");
    let s = D(6); let _ = s else { return }; println!("kept"); let q = 'l: { for i in [D(7), D(8)] { break 'l 3; } 4 }; println!("{q}");
    'm: for (i, x) in [D(9), D(10)].into_iter().enumerate() { if i == 0 { continue 'm; } break 'm; } println!("m"); 'n: for x in vec![D(11), D(12), D(13)] { for y in 0..2 { if y == 1 { continue 'n; } if x.0 == 12 { break 'n; } } } println!("n");
    'w: while D(14).0 > 3 { for _ in 0..1 { break 'w; } } println!("w");
}
