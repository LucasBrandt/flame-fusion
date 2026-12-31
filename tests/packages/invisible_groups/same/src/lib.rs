use proc_macro::{Group, TokenStream, TokenTree};
fn walk(s: TokenStream) -> TokenStream {
    s.into_iter().map(|t| match t {
        TokenTree::Group(g) => { let mut n = Group::new(g.delimiter(), walk(g.stream())); n.set_span(g.span()); TokenTree::Group(n) }
        t => t,
    }).collect()
}
#[proc_macro]
pub fn same(s: TokenStream) -> TokenStream { walk(s) }
#[proc_macro]
pub fn shown(s: TokenStream) -> TokenStream { format!("{:?}", s.to_string()).parse().unwrap() }
#[proc_macro]
pub fn id(s: TokenStream) -> TokenStream { s }
#[proc_macro]
pub fn cloned(s: TokenStream) -> TokenStream { let mut t = TokenStream::new(); t.extend([s.clone()]); let _ = s.into_iter().count(); t }
#[proc_macro]
pub fn iter(s: TokenStream) -> TokenStream { s.into_iter().collect() }
#[proc_macro]
pub fn outer(s: TokenStream) -> TokenStream { s.into_iter().map(|t| match t { TokenTree::Group(g) => { let mut n = Group::new(g.delimiter(), g.stream()); n.set_span(g.span()); TokenTree::Group(n) } t => t }).collect() }
#[proc_macro]
pub fn own(s: TokenStream) -> TokenStream { let g = TokenTree::from(Group::new(proc_macro::Delimiter::None, s)); let mut t: TokenStream = "2 *".parse().unwrap(); t.extend([g]); t }
#[proc_macro]
pub fn text(s: TokenStream) -> TokenStream { s.to_string().parse().unwrap() }
#[proc_macro_attribute]
pub fn attr(_: TokenStream, s: TokenStream) -> TokenStream { s }
#[proc_macro_attribute]
pub fn attr_iter(_: TokenStream, s: TokenStream) -> TokenStream { s.into_iter().collect() }
#[proc_macro_attribute]
pub fn attr_walk(_: TokenStream, s: TokenStream) -> TokenStream { walk(s) }
