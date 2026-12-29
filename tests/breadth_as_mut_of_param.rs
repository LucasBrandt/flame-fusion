fn fill(b: &mut [u8]) { for (i, x) in b.iter_mut().enumerate() { *x = i as u8 + 1; } }
fn arr<A>() -> Result<A, ()> where A: Sized + Default + AsMut<[u8]> { let mut val = Default::default(); fill(<A as AsMut<[u8]>>::as_mut(&mut val)); Ok(val) }
fn arr2<A: Default + AsMut<[u8]>>() -> A { let mut val: A = Default::default(); fill(val.as_mut()); val }
fn arr3<A: Default + AsRef<[u8]>>() -> (usize, A) { let val = Default::default(); (<A as AsRef<[u8]>>::as_ref(&val).len(), val) }
fn main() {
    let a: [u8; 4] = arr().unwrap();
    let b: Result<[u8; 2], ()> = arr();
    println!("{:?} {:?} {:?} {:?}", a, b, arr2::<[u8; 3]>(), arr3::<[u8; 3]>());
}
