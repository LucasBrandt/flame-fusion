//# sharded-slab = "0.1"
use sharded_slab::{Pool, Slab};
use std::sync::Arc;
fn main() {
    let slab = Slab::new();
    let k = slab.insert("hello world").unwrap();
    println!("{:?} {}", slab.get(k).map(|e| *e), slab.contains(k));
    println!("{} {:?}", slab.remove(k), slab.get(k).is_none());
    let slab = Arc::new(Slab::new());
    let s = slab.clone();
    let k = std::thread::spawn(move || s.insert(5).unwrap()).join().unwrap();
    println!("{:?}", slab.take(k));
    let pool: Pool<String> = Pool::new();
    let key = pool.create_with(|s| s.push_str("pooled")).unwrap();
    println!("{:?} {}", &*pool.get(key).unwrap(), pool.clear(key));
}
