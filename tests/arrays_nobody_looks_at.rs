// Larger than any memory, and never made.
#[derive(Clone, Copy)]
struct Foo;
fn told(n: u8) -> u8 { println!("told {n}"); n }
const NONE: Option<String> = None;
fn main() {
    let _ = [(); 4_000_000_000];
    let _ = [0u8; 4_000_000_000];
    let _ = [told(3); 4_000_000_000];
    let _ = [[told(4); 1 << 20]; 1 << 30];
    let _ = [told(5); 0];
    let _ = [NONE; 3];
    let foo = Foo;
    let _ = [foo; 4_000_000_000];
    let _ = [(Foo, (), foo, ((), Foo, [0; 0])); 4_000_000_000];
}
