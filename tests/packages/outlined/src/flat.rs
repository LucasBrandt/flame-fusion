// This is flat.rs, so what is next to it is `beside`, and what is in flat/ are its children.
mod child;
mod i {
    #[path = "d.rs"]
    mod d;
    pub fn f() {
        #[path = "d.rs"]
        mod e;
        d::hello();
        e::hello();
    }
}
pub fn check() {
    // In a block, `flat` is no longer part of the way.
    mod a {
        #[path = "b.rs"]
        pub mod b;
    }
    #[path = "c.rs"]
    mod c;
    child::hello();
    i::f();
    a::b::hello();
    c::hello();
    #[path = "flat/fragile.rs"]
    mod fragile;
    fragile::hello();
}
