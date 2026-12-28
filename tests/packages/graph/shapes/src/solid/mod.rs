mod cube;
pub use cube::Cube;

pub trait Volume {
    const SIDES: usize;
    fn volume(&self) -> u32;
    fn report(&self) -> alloc::string::String {
        alloc::format!("{} sides, volume {}", Self::SIDES, self.volume())
    }
}
