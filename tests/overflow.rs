// exit: 101
fn fact(n: i32) -> i32 {
    if n == 0 {
        1
    } else {
        n * fact(n - 1)
    }
}

fn main() {
    for i in [5, 12, 13] {
        println!("{}! = {}", i, fact(i));
    }
}
