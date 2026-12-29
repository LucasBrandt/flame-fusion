// Returns that leave before some variables have been assigned to, from inside of other scopes.
struct D(i32);
impl Drop for D {
    fn drop(&mut self) {
        print!("~{} ", self.0);
    }
}
fn pick(k: i32) -> Option<D> {
    let a = D(1);
    for i in 0..3 {
        let b = D(10 + i);
        if i == k {
            return Some(b);
        }
        let v: Vec<D> = (0..i).map(|x| D(20 + x)).collect();
        if v.len() as i32 > k + 1 {
            return v.into_iter().last();
        }
    }
    if k == 7 {
        let c = [D(3), D(4)];
        let n = c.iter().map(|x| x.0).sum::<i32>() + (D(5).0 + if a.0 == 1 { return None } else { D(6).0 });
        return Some(D(n));
    }
    Some(a)
}
fn main() {
    for k in [-1, 0, 2, 5, 7] {
        let r = pick(k).map(|d| d.0);
        println!("{k}: {r:?}");
    }
}
