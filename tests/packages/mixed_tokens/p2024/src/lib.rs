#![allow(warnings)]
extern crate proc_macro;
use proc_macro::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};

fn text(s: &str) -> TokenStream { s.parse().unwrap() }
fn re(input: TokenStream, span: &dyn Fn(Span) -> Span) -> TokenStream {
    input.into_iter().map(|t| match t {
        TokenTree::Group(g) => { let mut n = Group::new(g.delimiter(), re(g.stream(), span)); n.set_span(span(g.span())); TokenTree::Group(n) }
        mut t => { let s = span(t.span()); t.set_span(s); t }
    }).collect()
}
// What it is given, as if this macro had written it.
#[proc_macro] pub fn as_mine(input: TokenStream) -> TokenStream { re(input, &|_| Span::call_site()) }
#[proc_macro] pub fn as_mixed(input: TokenStream) -> TokenStream { mixed(input) }
fn mixed(input: TokenStream) -> TokenStream {
    input.into_iter().map(|t| match t {
        TokenTree::Group(g) => { let mut n = Group::new(g.delimiter(), mixed(g.stream())); n.set_span(Span::mixed_site()); TokenTree::Group(n) }
        TokenTree::Ident(ref i) if ["p", "boxed", "b"].contains(&&*i.to_string()) => t,
        mut t => { t.set_span(Span::mixed_site()); t }
    }).collect()
}
#[proc_macro] pub fn same(input: TokenStream) -> TokenStream { input }
// Only the names and words, the punctuation, or the brackets.
fn some(input: TokenStream, which: u8) -> TokenStream {
    input.into_iter().map(|t| match t {
        TokenTree::Group(g) => { let mut n = Group::new(g.delimiter(), some(g.stream(), which)); n.set_span(if which == 2 { Span::call_site() } else { g.span() }); TokenTree::Group(n) }
        TokenTree::Ident(mut i) => { if which == 0 { i.set_span(Span::call_site()); } TokenTree::Ident(i) }
        TokenTree::Punct(mut i) => { if which == 1 { i.set_span(Span::call_site()); } TokenTree::Punct(i) }
        t => t,
    }).collect()
}
#[proc_macro] pub fn words_mine(input: TokenStream) -> TokenStream { some(input, 0) }
#[proc_macro] pub fn puncts_mine(input: TokenStream) -> TokenStream { some(input, 1) }
#[proc_macro] pub fn groups_mine(input: TokenStream) -> TokenStream { some(input, 2) }
// Printed, and read again as this macro's own.
#[proc_macro] pub fn reread(input: TokenStream) -> TokenStream { text(&input.to_string()) }
#[proc_macro] pub fn located(input: TokenStream) -> TokenStream { re(input, &|s| s.located_at(Span::call_site())) }
#[proc_macro] pub fn resolved(input: TokenStream) -> TokenStream { re(input, &|s| s.resolved_at(Span::call_site())) }
// Each word on its own.
#[proc_macro] pub fn listed(input: TokenStream) -> TokenStream {
    let mut out = String::new();
    for t in input { out.push_str(&format!("{} ", match t { TokenTree::Ident(i) => format!("ident {}", i), TokenTree::Punct(p) => format!("punct {}", p), TokenTree::Literal(l) => format!("literal {}", l), TokenTree::Group(g) => format!("group {}", g) })); }
    TokenTree::Literal(Literal::string(&out)).into()
}
#[proc_macro] pub fn field(input: TokenStream) -> TokenStream {
    // `$value async` gives `$value.async`, with a new name of the same text.
    let mut all: Vec<TokenTree> = input.into_iter().collect();
    let name = all.pop().unwrap().to_string();
    let new = if name.starts_with("r#") { Ident::new_raw(&name[2..], Span::call_site()) } else { Ident::new(&name, Span::call_site()) };
    all.push(TokenTree::Punct(Punct::new('.', Spacing::Alone)));
    all.push(TokenTree::Ident(new));
    all.into_iter().collect()
}

// Names, in the words of this edition.
#[proc_macro] pub fn names(_: TokenStream) -> TokenStream { text("{ struct r#async { r#await: u8, r#try: u8 } let r#dyn = r#async { r#await: 3, r#try: 4 }; let r#gen = r#dyn.r#await * 10 + r#dyn.r#try; r#gen }") }
#[proc_macro] pub fn item(_: TokenStream) -> TokenStream { text("pub mod r#async { pub fn r#gen() -> &'static str { module_path!() } #[derive(Debug)] pub struct r#try { pub r#dyn: u8 } }") }

#[proc_macro] pub fn blocks(_: TokenStream) -> TokenStream { text("{ let c = async { 1 }; let d = async move { c.await + 1 }; let b: Box<dyn Fn() -> u8> = Box::new(|| 7); (run(d), b()) }") }
