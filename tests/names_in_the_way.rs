// Variables, fields and methods called what the generated Ruby calls something.
mod variables {
    use std::collections::HashMap;
    #[derive(Debug, Clone, PartialEq)] enum J { N(i32), L(Vec<J>), U }
    impl std::ops::AddAssign<i32> for J { fn add_assign(&mut self, o: i32) { match self { J::N(n) => *n += o, J::L(l) => l.iter_mut().for_each(|x| *x += o), J::U => *self = J::N(o) } } }
    impl std::ops::Index<usize> for J { type Output = J; fn index(&self, i: usize) -> &J { if let J::L(l) = self { &l[i] } else { self } } }
    impl std::ops::IndexMut<usize> for J { fn index_mut(&mut self, i: usize) -> &mut J { if let J::L(l) = self { &mut l[i] } else { self } } }
    impl J { fn bump(&mut self, x: usize, me: i32) -> Option<i32> { self[x] += me; let e = self.first()?; Some(e + me) } fn first(&self) -> Option<i32> { match &self[0] { J::N(n) => Some(*n), _ => None } } }
    fn q(x: Result<i32, String>, e: i32) -> Result<i32, String> { let v = x?; let tmp_1 = v + e; let this = tmp_1 * 2; Ok(this + e) }
    pub fn main() {
        let (x, me, new, now, this) = (0usize, 5, 1, 2, 3);
        let mut j = J::L(vec![J::N(1), J::U]);
        j[x] += me; j[new] += now; j[x + new] += this;
        println!("{j:?} {:?} {j:?}", j.clone().bump(x, me));
        println!("{:?} {:?}", q(Ok(1), 2), q(Err("e".into()), 2));
        let mut tmp_1 = Some(3); let mut tmp_2 = Some(4);
        std::mem::swap(&mut tmp_1, &mut tmp_2); if let Some(v) = &mut tmp_1 { *v += me; }
        println!("{tmp_1:?} {tmp_2:?}");
        let mut m: HashMap<&str, J> = HashMap::new(); let k = "k"; let v = 7; let h = 1;
        *m.entry(k).or_insert(J::U) += v; *m.entry(k).or_insert_with(|| J::N(h)) += v; println!("{m:?}");
        let mut arr = [[0i32; 2]; 2]; let (a, b, i, l) = (1, 0, 1, 0); arr[a][b] += 4; arr[i][l] <<= 1; let r = &mut arr[a]; r[b] -= 1; println!("{arr:?}");
        let mut get = 1; let mut set = 2; { let read = &mut get; let write = &mut set; *read += *write; *write += *read; std::mem::swap(read, write); } println!("{get} {set}");
        let mut old = J::N(1); let r = &mut old; *r = J::L(vec![r.clone(), J::U]); r[1] += 1; println!("{old:?}");
        let mut f = { let mut n = 0; move |x: i32| { n += x; n } }; let n = f(2); println!("{} {n}", f(3));
        let puts = 1; let print = 2; let raise = 3; let nil = 4; let p = 5; let ruby = 6; let format = 7; let lambda = 8; let proc = 9; let catch = 10; let throw = 11; println!("{}", puts + print + raise + nil + p + ruby + format + lambda + proc + catch + throw);
    }
}

mod fields_and_defaults {
    trait Named { fn name(&self) -> String { "anon".into() } fn id(&self) -> u32 { 7 } fn both(&self) -> String { format!("{}{}", self.name(), self.id()) } }
    struct A { name: String } struct B { id: u32, name: &'static str }
    impl Named for A {} impl Named for B { fn name(&self) -> String { format!("b{}", self.name) } }
    struct C { name: String } impl C { fn name(&self) -> &str { "own" } }
    pub fn main() { let a = A { name: "x".into() }; let b = B { id: 1, name: "y" }; println!("{} {} {} {} {} {}", a.name, a.name(), a.both(), b.id, b.id(), b.both());
     let d: Vec<Box<dyn Named>> = vec![Box::new(a), Box::new(b)]; for x in &d { println!("{} {}", x.name(), x.id()); } let c = C { name: "f".into() }; println!("{} {}", c.name, c.name()); }
}

mod cells {
    #[derive(Debug, Clone, Copy, PartialEq)] enum E { A, B(i32) }
    impl E { fn go(&mut self, me: i32, this: i32) -> i32 { *self = E::B(me + this); if let E::B(me) = self { *me += 1; } me - this } fn own(self, this: E) -> (E, E) { (this, self) } }
    struct L(i32); impl Drop for L { fn drop(&mut self) { println!("d{}", self.0); } }
    impl L { fn own(self, this: i32) -> i32 { let me = self.0 + this; me * 2 } }
    fn add(n: &mut i32, me: i32) { *n += me; }
    trait Go { fn go2(&mut self, me: &mut i32); } impl Go for i32 { fn go2(&mut self, me: &mut i32) { std::mem::swap(self, me); } }
    pub fn main() {
        let mut me = 5; add(&mut me, 2); let mut this = E::A; let r = this.go(me, 3); println!("{me} {this:?} {r} {:?}", this.own(E::A));
        let mut other = 1; me.go2(&mut other); println!("{me} {other}"); let mut f = |me: i32| { other += me; other }; f(2); println!("{} {}", f(3), L(4).own(1));
        let mut o = Some(1); { let me = &mut o; if let Some(x) = me { *x += 1; } *me = me.map(|m| m * 5); } println!("{o:?}");
    }
}

fn main() {
    variables::main();
    fields_and_defaults::main();
    cells::main();
}
