//! The library half of the package.
pub fn shout(s: &str) -> String {
    #[cfg(feature = "loud")]
    let s = s.to_uppercase();
    #[cfg(not(feature = "loud"))]
    let s = s.to_lowercase();
    s + if cfg!(feature = "polite") { ", please" } else { "!" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shouts() {
        assert_eq!(shout("hey"), "HEY!");
    }

    #[test]
    #[should_panic(expected = "too quiet")]
    fn panics() {
        panic!("much {} quiet", "too");
    }

    #[test]
    #[ignore = "slow"]
    fn slow() {
        loop {}
    }

    #[test]
    fn fallible() -> Result<(), std::num::ParseIntError> {
        let n: i32 = "12".parse()?;
        assert_eq!(n, 12);
        Ok(())
    }
}
