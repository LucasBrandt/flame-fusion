// Edition 2015: paths in `use` start at the crate root, and `async` and `dyn` are ordinary names.
extern crate tiny;

mod deep {
    pub mod deeper {
        use Counter;
        use tiny::twice;

        pub fn bump(c: &mut Counter) -> u32 {
            c.0 = twice(c.0);
            ::deep::tag(c)
        }
    }

    pub fn tag(c: &::Counter) -> u32 {
        c.0
    }
}

pub struct Counter(pub u32);

pub fn async(n: u32) -> u32 {
    let mut c = Counter(n);
    deep::deeper::bump(&mut c)
}
