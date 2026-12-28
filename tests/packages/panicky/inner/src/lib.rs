pub struct Bomb;

impl Drop for Bomb {
    fn drop(&mut self) {
        eprintln!("bomb");
    }
}

pub fn apply<T>(f: impl Fn(u32) -> T) -> T {
    let _bomb = Bomb;
    f(0)
}

#[cfg(test)]
mod tests {
    #[test]
    fn inner_works() {
        super::apply(|x| x);
    }
}
