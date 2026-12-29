// Values that are Copy, given to functions: nobody may notice whether they are copied.
#[derive(Clone, Copy, Debug, PartialEq)] struct V { x: f64, y: f64 }
#[derive(Clone, Copy, Debug)] struct B { at: V, speed: V, q: [i32; 3] }
impl std::ops::Add for V { type Output = V; fn add(self, o: V) -> V { V { x: self.x + o.x, y: self.y + o.y } } }
impl std::ops::AddAssign for V { fn add_assign(&mut self, o: V) { self.x += o.x; self.y += o.x; } }
fn id(v: V) -> V { v }
fn mutates(mut v: V) -> V { v.x += 100.0; v }
fn keep(v: V) -> B { B { at: v, speed: v, q: [1, 2, 3] } }
fn bump(v: V, w: &mut V) -> f64 { w.x += 1.0; v.x + w.x }
fn tail(q: [i32; 3]) -> [i32; 3] { q }
fn pick(v: V, w: V, first: bool) -> V { if first { v } else { w } }
fn opt(v: V) -> Option<V> { Some(v) }
fn tup(v: V) -> (V, V) { (v, v) }
fn rays(v: V) -> impl Iterator<Item = f64> { (0..3).map(move |i| v.x * i as f64) }
impl V { fn me(self) -> V { self } fn mm(mut self) -> V { self.y = -1.0; self } fn len(self) -> f64 { self.dot(self) } fn dot(self, o: V) -> f64 { self.x * o.x + self.y * o.y } }
fn sw(v: V) -> V { match v { V { x, .. } if x > 5.0 => v, w => w } }
fn main() {
    let mut b = keep(V { x: 1.0, y: 2.0 });
    let mut a = id(b.at); a.x = 9.0;
    let mut c = mutates(b.at); c.y = 8.0;
    let mut k = keep(b.at); k.at.x = 7.0; k.speed.y = 5.0;
    let n = bump(b.at, &mut b.speed); let m = { let mut z = b.at; bump(z, &mut z) };
    let mut t = tail(b.q); t[0] = 50;
    let mut p = pick(b.at, b.speed, true); p.x = -4.0;
    let mut o = opt(b.at); if let Some(v) = &mut o { v.x = 77.0; }
    let mut u = tup(b.at); u.0.x = 6.0;
    let it = rays(b.at); b.at.x += 1.0; let r: Vec<f64> = it.collect();
    let mut me = b.at.me(); me.x = 0.5; let mut mm = b.at.mm(); mm.x = 0.25;
    let mut s = sw(b.at); s.x = 44.0; let mut s2 = sw(V { x: 10.0, ..b.at }); s2.y = 3.0;
    b.at += b.at; b.at += b.speed; let l = b.at.len(); let sum = b.at + b.speed + b.at;
    let mut arr = [b.at, b.speed]; arr[0] += arr[1]; let i = 1; let j = 1; arr[i] += arr[j];
    println!("{a:?} {b:?} {c:?} {k:?} {n} {m} {t:?} {p:?} {o:?} {u:?} {r:?} {me:?} {mm:?} {s:?} {s2:?} {l} {sum:?} {arr:?}");
}
