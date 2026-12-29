// `ast::visit` is `ast::visitor::visit`, so finding it leads through `ast` twice.
pub mod ast {
    pub use crate::ast::visitor::{visit, Visitor};
    mod visitor {
        use crate::ast::Ast;
        pub trait Visitor {
            fn go(&mut self, a: &Ast) -> u8;
        }
        pub fn visit<V: Visitor>(ast: &Ast, mut v: V) -> u8 {
            v.go(ast)
        }
    }
    pub struct Ast(pub u8);
}
pub mod hir {
    use crate::ast::{self, Ast};
    pub struct Translator;
    struct Walk;
    impl ast::Visitor for Walk {
        fn go(&mut self, a: &Ast) -> u8 {
            a.0 * 2
        }
    }
    impl Translator {
        pub fn translate(&self, ast: &Ast) -> u8 {
            ast::visit(ast, Walk)
        }
    }
}
mod name {
    pub use self::inner::name;
    mod inner {
        pub fn name() -> &'static str {
            "name"
        }
    }
}
use name::name;
fn main() {
    println!("{} {} {}", hir::Translator.translate(&ast::Ast(4)), name(), name::name());
}
