#[path = "../../src/escape.rs"]
mod escape;

#[proc_macro]
pub fn escape(_: proc_macro::TokenStream) -> proc_macro::TokenStream {
    format!("{:?}", escape::all()).parse().unwrap()
}
