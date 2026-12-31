mod leaf;
mod in_line {
    pub mod leaf;
}
pub fn hello() {
    leaf::hello();
    in_line::leaf::hello();
}
