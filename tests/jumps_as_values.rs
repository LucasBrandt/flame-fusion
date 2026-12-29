// `return`, `break` and `continue` where a value is wanted, statements that are only a place, and names in patterns.
#[derive(Debug)]
struct D(&'static str);
impl Drop for D {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
#[allow(non_camel_case_types)]
enum color { red, green }
use color::*;
#[allow(non_upper_case_globals)]
const answer: i32 = 42;

fn never(x: i32) -> i32 {
    let y: i32 = { return x + 1 };
    y.max({ return 3 })
}
fn add(x: i32) -> i32 {
    x + { if x > 1 { return -1 } if x > 0 { return -2 } 7 }
}
fn tuple() -> i32 {
    let _t = (D("first"), { return 5; }, D("never"));
}
fn pick(o: Option<i32>) -> i32 {
    let y = match o { Some(x) => x, None => match 3 { _ => return 0 } };
    y * 2
}
fn name(c: color) -> &'static str {
    match c { red => "red", green => "green" }
}
fn is_answer(x: i32) -> bool {
    match x { answer => true, _ => false }
}
fn or_order((((a, _) | (_, a)), (b, _) | (_, b)): ((i32, i32), (i32, i32)), want: (i32, i32)) -> bool { (a, b) == want }

const PART: D = D("constant");

enum Door { Open(D), Shut }
impl Drop for Door {
    fn drop(&mut self) {
        println!("door {}", matches!(self, Door::Open(_)));
        if let Door::Open(_) = self {
            let was = std::mem::replace(self, Door::Shut);
            if let Door::Open(d) = &was {
                println!("shut {}", d.0);
            }
            std::mem::forget(was);
        }
    }
}

fn main() {
    println!("{} {} {} {} {} {}", never(8), add(1), add(2), tuple(), pick(None), pick(Some(4)));
    let mut v = Vec::new();
    for i in 0..5 {
        v.push(if i == 1 { continue } else if i == 3 { break } else { i });
    }
    println!("{v:?} {} {} {} {}", name(red), name(green), is_answer(42), is_answer(1));
    println!("{}", or_order(((1, 2), (3, 4)), (1, 3)));
    let mut tried = Vec::new();
    match ((1, 2), (3, 4)) {
        ((a, _) | (_, a), (b, _) | (_, b)) if { tried.push((a, b)); (a, b) == (2, 3) } => println!("{a} {b} {tried:?}"),
        _ => unreachable!(),
    }
    let x = D("x");
    x;
    println!("after x");
    { D("tail") };
    println!("after tail");
    let mut b = Box::new(D("one"));
    *b;
    println!("moved out");
    b = Box::new(D("two"));
    { b };
    println!("moved b");
    let none: [D; 0] = [PART; 0];
    let one = [PART; 1];
    println!("{none:?} {one:?} {}", PART.0);
    let _: std::rc::Rc<dyn Send> = std::rc::Rc::new(D("marker"));
    let (p, q): (D, D);
    q = D("q");
    p = D("p");
    let whole @ (color::red | color::green) = green;
    println!("{whole:?} {}", p.0.len() + q.0.len());
    { let _d = Door::Open(D("hinge")); }
    let _s = Door::Shut;
}
