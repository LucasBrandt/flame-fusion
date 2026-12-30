struct R<T> { b: T } struct Body(i32);
type Rq<T = Body> = R<T>;
fn f(r: Rq) -> i32 { r.b.0 }
struct H { r: Rq } impl H { fn g(self) -> i32 { self.r.b.0 } }
impl Rq { fn l(self) -> i32 { self.b.0 } }
fn main() { println!("{} {}", f(R { b: Body(4) }), H { r: R { b: Body(4) } }.g()); println!("{}", R { b: Body(3) }.l()); }
