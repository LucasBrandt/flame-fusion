#[derive(Debug)]
struct P { a: Option<u8>, b: (u8, u8) }
// A block that ends with a `let`, where its value is wanted.
enum One { It(u8, u8) }
const C: () = { let One::It(ref _a, _b) = One::It(1, 2); };
const D: [(); 2] = [{ let One::It(_a, _b) = One::It(1, 2); }, ()];
fn unit(_: ()) { println!("called") }
fn main() {
    let p = P { a: Some(3), b: (4, 5) };
    let u = { let P { a: Some(_n), .. } = &p else { panic!() }; let (_x, ref _y) = p.b; };
    println!("{:?} {:?} {:?}", u, C, D);
    let w: () = { let One::It(_a, _b) = One::It(1, 2); };
    unit({ let One::It(_a, _b) = One::It(1, 2); });
    unit(if p.b.0 == 4 { let One::It(_a, _b) = One::It(1, 2); } else { let One::It(_a, _b) = One::It(1, 2); });
    let r = loop { break { let One::It(_a, _b) = One::It(1, 2); }; };
    let f = || { let One::It(_a, _b) = One::It(1, 2); };
    println!("{:?} {:?} {:?}", w, r, f());
    let m = match p.a { Some(3) => { let One::It(_a, _b) = One::It(1, 2); } _ => {} };
    println!("{m:?}");
}
