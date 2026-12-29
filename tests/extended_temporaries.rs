struct L(u32);
impl Drop for L { fn drop(&mut self) { print!("d{} ", self.0); } }
struct P { a: L, b: L }
fn mk(n: u32) -> L { L(n) }
fn main() {
    { let (ref a, ref b) = (L(1), L(2)); print!("{} {} ", a.0, b.0); } println!();
    { let (ref a, b) = (L(1), L(2)); print!("{} {} ", a.0, b.0); } println!();
    { let (_, ref b, _) = (L(1), 2, L(3)); print!("{} ", b); } println!();
    { let P { ref a, b } = P { a: L(1), b: L(2) }; print!("{} {} ", a.0, b.0); } println!();
    { let P { ref mut a, .. } = P { a: L(1), b: L(2) }; a.0 = 5; print!("{} ", a.0); } println!();
    { let [ref a, _] = [L(1), L(2)]; print!("{} ", a.0); } println!();
    { let x = &(mk(1), mk(2)).1; let y = &mk(3); print!("{} {} ", x.0, y.0); } println!();
    { let x = P { a: mk(1), b: mk(2) }; let P { ref a, .. } = x; let z = L(3); print!("{} {} ", a.0, z.0); } println!();
    { let (a, _) = (&L(1), &L(2)); print!("{} ", a.0); } println!();
    { let x = Some(&L(1)); let y = [&L(2), &L(3)]; print!("{} {} ", x.unwrap().0, y[0].0); } println!();
    { let x: &dyn std::any::Any = &L(4); print!("{} ", x.is::<L>()); } println!();
    { let x: &[L] = &[L(1), L(2)]; let s = &vec![L(3)][..]; print!("{} {} ", x.len(), s.len()); } println!();
    { let ref a = L(1); let &ref b = &L(2); print!("{} {} ", a.0, b.0); } println!();
    { let x = &mut L(1); *x = L(2); print!("m "); } println!();
    { let x = &L(1) as *const L as usize != 0; print!("{} ", x); } println!();
    { let _ = (&L(1), L(2)); print!("x "); let _ = Some(L(3)); let _ = &Some(L(4)); print!("y "); } println!();
    { let a = if true { &L(1) } else { &L(2) }; print!("{} ", a.0); } println!();
    { let a = match 1 { 1 => { let _q = L(9); L(1) }, _ => L(2) }; print!("{} ", a.0); } println!();
}
