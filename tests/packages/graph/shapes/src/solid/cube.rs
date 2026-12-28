use crate::solid::Volume;

pub struct Cube(pub u32);

impl Volume for Cube {
    const SIDES: usize = 6;
    fn volume(&self) -> u32 {
        self.0.pow(3)
    }
}
