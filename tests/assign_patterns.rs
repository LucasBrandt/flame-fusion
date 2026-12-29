struct Z {
    a: i32,
    b: i32,
    c: (i32, i32),
}
struct W(i32, i32);
enum O {
    X(i32),
}
fn main() {
    nothing_taken();
    rest();
    let a;
    let d;
    Z { a, b: _, c: (_, d) } = Z { a: 44, b: 1, c: (1, 2) };
    println!("{a} {d}");
    let (mut p, mut q) = (1, 2);
    W(p, _) = W(5, 6);
    Z { a: q, .. } = Z { a: 7, b: 1, c: (1, 2) };
    println!("{p} {q}");
    [p, .., q] = [1, 2, 3, 4];
    println!("{p} {q}");
    O::X(p) = O::X(9);
    println!("{p}");
    _ = p;
    let mut v = vec![1, 2, 3];
    (v[0], v[1]) = (v[1], v[0]);
    println!("{v:?}");
    let mut z = Z { a: 1, b: 2, c: (3, 4) };
    (z.a, z.c.1) = (z.c.1, z.a);
    println!("{} {}", z.a, z.c.1);
}
fn rest() {
    let mut b = 0;
    let mut a = 1;
    (.., b) = (1, 2, 3);
    println!("{b}");
    (a, ..) = (7, 8, 9);
    println!("{a}");
    [a, .., b] = [1, 2, 3];
    println!("{a}{b}");
    (a, (b, _)) = (4, (5, 6));
    println!("{a}{b}");
}

fn nothing_taken() {
    let (mut a, mut b);
    (..) = (3, 4);
    ((a, .., b), .., (..)) = ((4, 5), ());
    println!("{a} {b}");
    (a, ..) = (1, 2);
    (.., b) = (1, 2);
    println!("{a} {b}");
}
