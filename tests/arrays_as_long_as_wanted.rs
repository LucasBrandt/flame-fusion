// `[x; _]`: the length comes from wherever the array goes.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
struct P(i32);
struct Grid<const W: usize, const H: usize> {
    cells: [[u8; W]; H],
}
impl<const W: usize, const H: usize> Grid<W, H> {
    fn new() -> Self {
        Grid { cells: [[7; _]; _] }
    }
}
fn three() -> [u8; 3] {
    let x: [u8; _] = [0; _];
    x
}
fn takes(a: [P; 2]) -> i32 {
    a.iter().map(|p| p.0).sum()
}
fn of<const N: usize>(x: i32) -> [i32; N] {
    let mut a = [x; _];
    for (i, y) in a.iter_mut().enumerate() {
        *y += i as i32;
    }
    a
}
fn next() -> i32 {
    println!("once");
    4
}

fn main() {
    assert_eq!([0; _], three());
    println!("{:?} {}", three(), takes([P(4); _]));
    println!("{:?} {:?}", of::<4>(2), of::<0>(1));
    let g = Grid::<3, 2>::new();
    println!("{:?}", g.cells);
    let mut names: [String; 3] = [const { String::new() }; _];
    names[1].push('x');
    println!("{names:?}");
    let a: [_; 2] = [next(); _];
    let [b, c]: [i32; 2] = [a[0] + 1; _];
    println!("{a:?} {b} {c}");
    let mut buf = [0u8; _];
    buf.copy_from_slice(&[1, 2, 3, 4]);
    let all: [u8; 4] = buf;
    println!("{all:?} {}", size_of_val(&buf));
}
