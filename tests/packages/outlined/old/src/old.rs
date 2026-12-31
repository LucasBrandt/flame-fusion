#[macro_use]
extern crate pm;
#[macro_export]
macro_rules! asks {
    ($f:ident, $file:expr) => {
        fn $f() {
            #[path = $file]
            mod asked;
            asked::hello();
            #[shown(ASKED)]
            mod around { #[path = "around.rs"] pub mod inner; }
            around::inner::hello();
            println!("{}", ASKED);
        }
    };
}

pub mod part;
pub mod deep;

pub struct Thing;
impl Thing {
    pub fn method(&self) {
        #[shown(SEEN)]
        #[path = "part/one.rs"]
        mod one;
        one::hello();
        println!("{}", SEEN);
        // What the macro leaves is a module with another file.
        #[elsewhere]
        #[path = "nowhere.rs"]
        mod moved;
        moved::hello();
    }
}
