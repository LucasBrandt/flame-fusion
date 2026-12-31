pub fn check() {
    #[path = "deep/er/top.rs"]
    mod top;
    top::check();
}
