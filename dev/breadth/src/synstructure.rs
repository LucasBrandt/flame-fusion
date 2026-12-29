//# synstructure = "0.14"
//# syn = "3"
//# quote = "1"
use quote::quote;
use synstructure::{BindStyle, Structure};
fn main() {
    let di: syn::DeriveInput = syn::parse_quote! { enum A<T> { B(i32, T), C { x: u8 }, D } };
    let mut s = Structure::new(&di);
    let body = s.each(|bi| quote!(walk(#bi)));
    println!("{body}");
    s.bind_with(|_| BindStyle::Move);
    println!("{}", s.fold(quote!(0), |acc, bi| quote!(#acc + #bi)));
    println!("{}", s.gen_impl(quote! { gen impl Walk for @Self { fn walk(&self) { match *self { #body } } } }));
}
