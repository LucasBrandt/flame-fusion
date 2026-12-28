#[derive(Debug)]
pub struct Point; // not the one from `shapes`

pub fn twice(n: u32) -> u32 {
    n * 2
}

pub fn extra() -> &'static str {
    if cfg!(feature = "extra") { "with extra" } else { "plain" }
}
