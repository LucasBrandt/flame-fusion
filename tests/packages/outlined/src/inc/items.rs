mod near;
fn included() {
    #[path = "near.rs"]
    mod again;
    again::hello();
    mod x {
        #[path = "third.rs"]
        pub mod third;
    }
    x::third::hello();
}
