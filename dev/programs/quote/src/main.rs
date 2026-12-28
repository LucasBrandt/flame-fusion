use quote::{format_ident, quote, ToTokens, quote_spanned};
use proc_macro2::{Span, TokenStream};
struct Pair(String, u32);
impl ToTokens for Pair {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let (a, b) = (format_ident!("{}", self.0), self.1);
        tokens.extend(quote!(#a = #b));
    }
}
fn main() {
    let name = format_ident!("Thing{}", 3u8);
    let fields = vec![format_ident!("a"), format_ident!("b"), format_ident!("r#type")];
    let types = [quote!(u8), quote!(Vec<String>), quote!(&'static str)];
    let pairs = vec![Pair("x".into(), 1), Pair("y".into(), 2)];
    let t = quote! {
        #[derive(Clone)]
        pub struct #name<'a, T: ?Sized> where T: 'a { #(pub #fields: #types,)* }
        impl #name { fn f(&self) -> bool { #(self.#fields == 1.5)&&* || !x }  const S: &str = "s"; }
        #(#pairs);*
    };
    println!("{}", t);
    let opt: Option<u8> = None;
    let some = Some('x');
    println!("[{}] [{}]", quote!(#opt), quote!(#some 1 #opt));
    let s = quote_spanned!(Span::call_site()=> a::b!(c) #name);
    println!("{}", s);
    println!("{}", quote!(#(#fields),* => #(#fields #types)*));
}
