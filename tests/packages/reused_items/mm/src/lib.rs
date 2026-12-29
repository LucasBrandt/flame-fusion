use proc_macro::TokenStream;
#[proc_macro] pub fn merge(item: TokenStream) -> TokenStream { let mut it = item.into_iter(); while let Some(t) = it.next() { if t.to_string() == "," { break; } } it.collect() }
#[proc_macro_attribute] pub fn template(_: TokenStream, item: TokenStream) -> TokenStream {
    let name = item.into_iter().nth(1).unwrap().to_string();
    format!("macro_rules! {name} {{ ($test:item) => {{ $crate::mm::merge! {{ a b, $test }} }} }} #[allow(unused_imports)] use {name};").parse().unwrap()
}
#[proc_macro_attribute] pub fn apply(args: TokenStream, item: TokenStream) -> TokenStream { format!("{args} ! {{ {item} }}").parse().unwrap() }
