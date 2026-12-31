extern crate m2015;
extern crate m2018;
extern crate m2021;
extern crate m2024;
#[path = "../../module.rs"] mod thing;
include!("../../root.rs");
mod first { include!("../../first.rs"); }
mod second { include!("../../second.rs"); }
mod third { include!("../../third.rs"); }
