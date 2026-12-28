// exit: 1
#[derive(Debug)]
enum Bad {
    Digit(char),
    Empty,
}

fn digits(s: &str) -> Result<u32, Bad> {
    if s.is_empty() {
        return Err(Bad::Empty);
    }
    let mut n = 0u32;
    for c in s.chars() {
        n = n * 10 + c.to_digit(10).ok_or(Bad::Digit(c))?;
    }
    Ok(n)
}

fn main() -> Result<(), Bad> {
    println!("{}", digits("123")?);
    println!("{:?}", digits(""));
    digits("12a")?;
    println!("unreachable");
    Ok(())
}
