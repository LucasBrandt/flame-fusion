use std::panic::catch_unwind;

mod sub {
    pub fn fail() {
        todo!("later")
    }
}

fn main() {
    let _ = catch_unwind(|| helper::third(&[1]));
    let _ = catch_unwind(|| helper::positive(-1));
    let _ = catch_unwind(|| helper::must!(None::<i32>));
    let _ = catch_unwind(|| helper::dig(3));
    let _ = catch_unwind(|| inner::apply(|x| 1 / x));
    let _ = catch_unwind(sub::fail);
    println!("done");
}

#[cfg(test)]
mod tests {
    #[test]
    #[should_panic(expected = "is negative")]
    fn negative() {
        helper::positive(-3);
    }
}
