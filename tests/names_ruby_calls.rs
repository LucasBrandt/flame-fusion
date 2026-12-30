// Functions of the program's with names that Ruby calls by itself, next to structs that are compared.
fn to_str(n: i32) -> i32 {
    n + 1
}
fn to_ary(n: i32) -> i32 {
    n + 2
}
fn to_s(n: i32) -> i32 {
    n + 3
}
#[derive(Debug, Clone, PartialEq)]
struct Object {
    then: i32,
    catch: i32,
}
#[derive(Debug, Clone, PartialEq)]
struct Pair(i32, String);
fn main() {
    let x = Object {
        then: to_str(1),
        catch: to_ary(1),
    };
    println!("{:?} {} {}", x, x == x.clone(), to_s(1));
    let y = Pair(1, "a".into());
    println!("{:?} {}", y, y == Pair(1, "b".into()));
}
