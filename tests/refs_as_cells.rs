// Patterns look through references to enums also where those know their address.
#[repr(u8)] #[derive(Debug, Clone, Copy, PartialEq)] enum Op { Get(u16), Stop }
#[repr(C)] struct Raw { tag: u8, pad: u8, n: u16 }
fn name(x: &Op, y: &Op) -> String { match (x, y) { (Op::Get(a), Op::Get(b)) => format!("{a} {b}"), (Op::Stop, _) => "stop".into(), (Op::Get(n), Op::Stop) => format!("{n}.") } }
fn main() {
    let (a, b, c) = (Raw { tag: 0, pad: 0, n: 7 }, Raw { tag: 0, pad: 1, n: 8 }, Raw { tag: 1, pad: 0, n: 0 });
    let see = |r: &Raw| -> Op { unsafe { *std::mem::transmute::<&Raw, &Op>(r) } };
    let (x, y): (&Op, &Op) = unsafe { (std::mem::transmute(&a), std::mem::transmute(&b)) };
    println!("{} {} {:?}", name(x, y), name(&see(&c), x), see(&b));
    if let [Op::Get(n), Op::Stop] = [x, &Op::Stop] { println!("{n}"); }
    match Some(x) { Some(Op::Get(n)) if *n > 5 => println!("{n} {}", *x == see(&a)), _ => println!("no") }
    println!("{}", std::ptr::eq(x, x));
}
