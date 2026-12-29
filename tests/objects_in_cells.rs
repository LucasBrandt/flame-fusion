// Generic traits as trait objects inside cells and locks, and families of operators.
mod families {
    use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
    use std::fmt::{Debug, Display};
    use std::ops::{Add, Mul, Sub, Div, Neg, Index, Not, Shr, BitOr, RangeInclusive};
    use std::rc::Rc; use std::cell::RefCell;
    // trait families
    trait Convert<To> { fn convert(&self) -> To; fn twice(&self) -> (To, To) { (self.convert(), self.convert()) } }
    #[derive(Debug, Clone, Copy, PartialEq)] struct Cm(f64);
    impl Convert<f64> for Cm { fn convert(&self) -> f64 { self.0 / 100.0 } }
    impl Convert<String> for Cm { fn convert(&self) -> String { format!("{}cm", self.0) } fn twice(&self) -> (String, String) { ("no".into(), "yes".into()) } }
    impl Convert<i32> for Cm { fn convert(&self) -> i32 { self.0 as i32 } }
    fn all<T>(v: &[Box<dyn Convert<T>>]) -> Vec<T> { v.iter().map(|c| c.convert()).collect() }
    fn gen<C: Convert<i32> + Convert<String>>(c: C) -> String { let n: i32 = c.convert(); let s: String = c.convert(); format!("{n}{s}{:?}", Convert::<i32>::twice(&c)) }
    // observer with generic event
    trait Listener<E> { fn on(&mut self, e: &E); }
    struct Count(usize); impl<E> Listener<E> for Count { fn on(&mut self, _: &E) { self.0 += 1; } }
    struct Log<T>(Vec<T>); impl<E: ToString> Listener<E> for Log<String> { fn on(&mut self, e: &E) { self.0.push(e.to_string()); } }
    impl<E, F: FnMut(&E)> Listener<E> for Option<F> { fn on(&mut self, e: &E) { if let Some(f) = self { f(e) } } }
    struct Subject<'a, E> { all: Vec<Rc<RefCell<dyn Listener<E> + 'a>>> }
    impl<'a, E> Subject<'a, E> { fn new() -> Self { Subject { all: vec![] } } fn add<L: Listener<E> + 'a>(&mut self, l: L) -> Rc<RefCell<L>> { let r = Rc::new(RefCell::new(l)); self.all.push(r.clone()); r } fn fire(&self, e: E) { for l in &self.all { l.borrow_mut().on(&e); } } }
    // operators on references and mixed types
    #[derive(Debug, Clone, PartialEq, Default)] struct V(Vec<i64>);
    impl Add for &V { type Output = V; fn add(self, o: &V) -> V { V(self.0.iter().zip(&o.0).map(|(a, b)| a + b).collect()) } }
    impl Add<i64> for V { type Output = V; fn add(mut self, o: i64) -> V { self.0.iter_mut().for_each(|x| *x += o); self } }
    impl Mul<&V> for i64 { type Output = V; fn mul(self, o: &V) -> V { V(o.0.iter().map(|x| x * self).collect()) } }
    impl Mul for &V { type Output = i64; fn mul(self, o: &V) -> i64 { self.0.iter().zip(&o.0).map(|(a, b)| a * b).sum() } }
    impl Neg for V { type Output = V; fn neg(self) -> V { -1 * &self } }
    impl Not for &V { type Output = bool; fn not(self) -> bool { self.0.is_empty() } }
    impl<F: Fn(i64) -> i64> Shr<F> for V { type Output = V; fn shr(self, f: F) -> V { V(self.0.into_iter().map(f).collect()) } }
    impl Index<RangeInclusive<usize>> for V { type Output = [i64]; fn index(&self, r: RangeInclusive<usize>) -> &[i64] { &self.0[r] } }
    fn lerp<T>(a: T, b: T, t: f64) -> T where T: Copy + Add<Output = T> + Sub<Output = T> + Mul<f64, Output = T> { a + (b - a) * t }
    impl Add for Cm { type Output = Cm; fn add(self, o: Cm) -> Cm { Cm(self.0 + o.0) } } impl Sub for Cm { type Output = Cm; fn sub(self, o: Cm) -> Cm { Cm(self.0 - o.0) } } impl Mul<f64> for Cm { type Output = Cm; fn mul(self, k: f64) -> Cm { Cm(self.0 * k) } } impl Div for Cm { type Output = f64; fn div(self, o: Cm) -> f64 { self.0 / o.0 } }
    fn mean<'a, T, I>(it: I) -> Option<f64> where T: 'a + Copy + Into<f64>, I: IntoIterator<Item = &'a T> { let (n, s) = it.into_iter().fold((0u32, 0.0), |(n, s), x| (n + 1, s + (*x).into())); (n > 0).then(|| s / f64::from(n)) }
    fn invert<K, V, M>(m: M) -> BTreeMap<V, Vec<K>> where M: IntoIterator<Item = (K, V)>, V: Ord, K: Ord { let mut out: BTreeMap<V, Vec<K>> = BTreeMap::new(); for (k, v) in m { out.entry(v).or_default().push(k); } out.values_mut().for_each(|v| v.sort()); out }
    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)] struct Set8(u8);
    impl BitOr for Set8 { type Output = Self; fn bitor(self, o: Self) -> Self { Set8(self.0 | o.0) } } impl FromIterator<u8> for Set8 { fn from_iter<I: IntoIterator<Item = u8>>(i: I) -> Self { i.into_iter().map(|b| Set8(1 << b)).fold(Set8(0), BitOr::bitor) } }
    impl IntoIterator for Set8 { type Item = u8; type IntoIter = std::iter::Filter<std::ops::Range<u8>, Box<dyn Fn(&u8) -> bool>>; fn into_iter(self) -> Self::IntoIter { (0..8).filter(Box::new(move |b| self.0 >> b & 1 == 1)) } }
    pub fn main() {
        let c = Cm(250.0);
        println!("{:?} {:?} {:?}", all::<f64>(&[Box::new(c), Box::new(Cm(1.0))]), all::<String>(&[Box::new(c)]), all::<i32>(&[Box::new(c)])); println!("{}", gen(c));
        let d: &dyn Convert<String> = &c; let e: &dyn Convert<f64> = &c; println!("{:?} {:?}", d.twice(), e.twice());
        let mut heard = vec![]; { let mut s = Subject::new(); let n = s.add(Count(0)); let l = s.add(Log(vec![])); s.add(Some(|e: &i32| heard.push(*e * 2))); s.fire(3); s.fire(-1); println!("{} {:?} {}", n.borrow().0, l.borrow().0, s.all.len()); } println!("{heard:?}");
        let (a, b) = (V(vec![1, 2, 3]), V(vec![4, 5, 6])); println!("{:?} {} {:?} {:?} {}", &a + &b, &a * &b, (2 * &a) + 1, -b.clone(), !&a); println!("{:?} {:?}", (a.clone() >> |x| x * x)[1..=2].to_vec(), a);
        println!("{:?} {} {}", lerp(Cm(1.0), Cm(3.0), 0.25), lerp(1.0, 2.0, 0.5), Cm(3.0) / Cm(2.0));
        println!("{:?} {:?} {:?}", mean(&[1i32, 2, 4]), mean(&HashSet::<u8>::new()), mean(&VecDeque::from([1.5f32, 2.5])));
        println!("{:?}", invert(HashMap::from([("a", 1), ("b", 2), ("c", 1)]))); println!("{:?}", invert(vec!['x', 'y', 'z'].into_iter().enumerate()));
        let s: Set8 = [1, 3, 5].into_iter().collect(); println!("{s:?} {:?}", (s | Set8(1)).into_iter().map(|b| b.to_string()).collect::<Vec<_>>().join("+"));
        fn show(x: impl Display + Copy, y: &dyn Debug) -> String { format!("{x}{x}{y:?}") } println!("{}", show('c', &Some("x")));
    }
}

mod cells {
    use std::cell::RefCell; use std::rc::{Rc, Weak}; use std::sync::{Arc, Mutex, RwLock};
    trait Obs<E> { fn on(&mut self, e: &E); fn n(&self) -> usize { 0 } }
    struct Count(usize); impl<E> Obs<E> for Count { fn on(&mut self, _: &E) { self.0 += 1; } fn n(&self) -> usize { self.0 } }
    struct Log(Vec<String>); impl<E: ToString> Obs<E> for Log { fn on(&mut self, e: &E) { self.0.push(e.to_string()); } }
    pub fn main() {
        let c = Rc::new(RefCell::new(Count(0))); let l = Rc::new(RefCell::new(Log(vec![])));
        let all: Vec<Rc<RefCell<dyn Obs<i32>>>> = vec![c.clone(), l.clone()];
        for i in 0..3 { for o in &all { o.borrow_mut().on(&i); } }
        let w: Weak<RefCell<dyn Obs<i32>>> = Rc::downgrade(&all[0]); w.upgrade().unwrap().borrow_mut().on(&1);
        println!("{} {:?} {} {}", c.borrow().0, l.borrow().0, all[0].borrow().n(), Rc::strong_count(&c));


        let q = RefCell::new(Count(7)); let d: &RefCell<dyn Obs<bool>> = &q; d.borrow_mut().on(&true); println!("{}", q.borrow().0);
    }
}

mod locks {
    use std::sync::{Arc, Mutex, RwLock};
    trait Obs<E> { fn on(&mut self, e: &E); fn n(&self) -> usize { 0 } }
    struct Count(usize); impl<E> Obs<E> for Count { fn on(&mut self, _: &E) { self.0 += 1; } fn n(&self) -> usize { self.0 } }
    struct Log(Vec<String>); impl<E: ToString> Obs<E> for Log { fn on(&mut self, e: &E) { self.0.push(e.to_string()); } }
    pub fn main() {
        let l = Arc::new(Mutex::new(Log(vec![]))); let s: Vec<Arc<Mutex<dyn Obs<char>>>> = vec![Arc::new(Mutex::new(Count(5))), l.clone()]; for o in &s { o.lock().unwrap().on(&'x'); println!("{}", o.lock().unwrap().n()); }
        let r: Arc<RwLock<dyn Obs<char>>> = Arc::new(RwLock::new(Count(1))); r.write().unwrap().on(&'1'); println!("{} {:?}", r.read().unwrap().n(), l.lock().unwrap().0);
    }
}

fn main() {
    families::main();
    cells::main();
    locks::main();
}
