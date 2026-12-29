// What an array pattern says about try_into, what a deref says about a type parameter.
mod arrays {
    fn a(s: &str) -> Result<(u16, u16), String> {
        let [h, m] = s.split(':').map(|p| p.parse::<u16>()).collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?.try_into().map_err(|v: Vec<u16>| format!("{} parts", v.len()))?;
        Ok((h, m))
    }
    fn b(v: &[i32]) -> i32 { let [x, y, z] = v.try_into().unwrap_or([0; 3]); x + y * z }
    fn c(v: Vec<i32>) -> Option<i32> { let [x, _]: [i32; 2] = v.try_into().ok()?; Some(x) }
    fn d(v: Vec<i32>) -> Option<i32> { let [x, _] = v.try_into().ok()?; Some(x) }
    pub fn main() {
        for s in ["1:2", "1", "1:2:3", "x"] { println!("{:?}", a(s)); }
        println!("{} {}", b(&[1, 2, 3]), b(&[1]));
        println!("{:?} {:?} {:?} {:?}", c(vec![1, 2]), c(vec![1]), d(vec![4, 5]), d(vec![]));
    }
}

mod derefs {
    use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
    use std::collections::BTreeMap; use std::rc::Rc; use std::cell::{RefCell, RefMut};
    fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(PoisonError::into_inner) }
    fn open<T>(m: &RefCell<T>) -> RefMut<'_, T> { m.borrow_mut() }
    fn first<T: Clone>(m: &[T]) -> T { m[0].clone() }
    struct S(Arc<Mutex<BTreeMap<String, u32>>>, Rc<RefCell<Vec<u8>>>, Box<Vec<String>>, Rc<Vec<String>>);
    pub fn main() {
        let s = S(Arc::default(), Rc::default(), Box::new(vec!["b".into()]), Rc::new(vec!["r".into()]));
        let mut map = lock(&s.0);
        *map.entry("a".into()).or_insert(1) += 1;
        drop(map);
        let mut v = open(&s.1); v.push(3); drop(v);
        println!("{:?} {:?} {} {}", lock(&s.0), open(&s.1), first(&s.2).len(), first(&s.3).len());
    }
}

mod sums {
    use std::iter::{Sum, Product};
    #[derive(Debug, Clone, PartialEq)] struct P<R>(Vec<R>);
    impl<'a, R: Copy> Sum<&'a P<R>> for P<R> { fn sum<I: Iterator<Item = &'a P<R>>>(it: I) -> Self { it.fold(P(vec![]), |mut a, b| { a.0.extend(&b.0); a }) } }
    impl<R: Copy> Sum for P<R> { fn sum<I: Iterator<Item = P<R>>>(it: I) -> Self { P(it.flat_map(|p| p.0).collect()) } }
    impl<R: Copy> Product<R> for P<R> { fn product<I: Iterator<Item = R>>(it: I) -> Self { P(it.collect()) } }
    pub fn main() {
        let (p, q) = (P(vec![1, 2]), P(vec![3]));
        println!("{:?}", [&p, &q].into_iter().sum::<P<_>>());
        let t: P<_> = [p.clone(), q.clone()].iter().sum(); println!("{t:?}");
        println!("{:?}", vec![p.clone(), q].into_iter().sum::<P<_>>());
        println!("{:?}", [1.5, 2.5].into_iter().product::<P<_>>());
    }
}

fn main() {
    arrays::main();
    derefs::main();
    sums::main();
}
