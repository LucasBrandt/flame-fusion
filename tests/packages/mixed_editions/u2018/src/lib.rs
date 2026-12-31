#[path = "../../module.rs"] mod thing;
include!("../../root.rs");
mod first { include!("../../first.rs"); }
mod second { include!("../../second.rs"); }
mod third { include!("../../third.rs"); }
mod fourth { include!("../../fourth.rs"); }
pub fn more() { fourth::run(); }
