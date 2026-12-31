pub fn check() {
    #[path = "leaf.rs"]
    mod leaf;
    leaf::hello();
    fn inner() {
        #[path = "../../part/one.rs"]
        mod other;
        other::hello();
    }
    inner();
}
