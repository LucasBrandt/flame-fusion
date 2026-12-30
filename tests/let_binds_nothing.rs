// A pattern without names moves nothing and looks at nothing, not even at what has been moved.
#[derive(Debug)]
struct D(i32);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
struct T { a: D, b: (D, i32) }
enum One { Only(D, D) }
fn main() {
    let t = T { a: D(1), b: (D(2), 3) };
    drop(t);
    let T { .. } = t;
    let t = T { a: D(4), b: (D(5), 6) };
    drop(t.a);
    let T { b: (_, _), .. } = t;
    println!("b is there: {:?}", t.b);
    let o = One::Only(D(7), D(8));
    let f = move || drop(o);
    let One::Only(_, _) = o;
    f();
    let (_, ..) = (D(9), D(10), 11);
    println!("end");
}
