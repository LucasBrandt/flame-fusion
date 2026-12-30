// refused: cannot look at the bytes of `String`
// Which of the three words is the length is rustc's to choose.
fn main() {
    let s = String::from("text");
    let words: [usize; 3] = unsafe { std::mem::transmute(s) };
    println!("{}", words.contains(&4));
}
