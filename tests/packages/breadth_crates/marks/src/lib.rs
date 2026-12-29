//! Like tokio's, this crate has a macro called `main`.
use proc_macro::{TokenStream, TokenTree};

#[proc_macro_attribute]
pub fn main(args: TokenStream, item: TokenStream) -> TokenStream {
    entry::main(args, item)
}

mod entry {
    use super::*;
    pub fn main(args: TokenStream, item: TokenStream) -> TokenStream {
        let mut out: TokenStream = format!("fn announced() -> &'static str {{ {:?} }}", args.to_string()).parse().unwrap();
        out.extend(item.into_iter().filter(|t| !matches!(t, TokenTree::Ident(i) if i.to_string() == "async")));
        out
    }
}
