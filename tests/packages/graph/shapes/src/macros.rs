macro_rules! getters {
    ($($(#[$meta:meta])* $vis:vis fn $name:ident -> $value:expr;)*) => {
        $($(#[$meta])* $vis fn $name() -> i32 { $value })*
    };
}
