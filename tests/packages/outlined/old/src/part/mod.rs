// This is a mod.rs, so its children are next to it.
mod one;
pub fn check() {
    #[path = "one.rs"]
    mod again;
    one::hello();
    again::hello();
    asks!(here, "one.rs");
    here();
}
