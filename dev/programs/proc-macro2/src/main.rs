use proc_macro2::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};
use std::str::FromStr;
fn walk(ts: TokenStream, depth: usize) {
    for t in ts {
        match t {
            TokenTree::Group(g) => {
                println!("{:w$}{:?}", "", g.delimiter(), w = depth);
                walk(g.stream(), depth + 2);
            }
            TokenTree::Ident(i) => println!("{:w$}ident {}", "", i, w = depth),
            TokenTree::Punct(p) => println!("{:w$}punct {} {:?}", "", p.as_char(), p.spacing(), w = depth),
            TokenTree::Literal(l) => println!("{:w$}lit {}", "", l, w = depth),
        }
    }
}
fn main() {
    println!("{} {}", unicode_ident::is_xid_start('é'), unicode_ident::is_xid_continue('-'));
    let src = "/// doc\nfn f<'a>(x: &'a str) -> Vec<u8> { x.len() + 1.5e3f32 + 'c' as u8; b\"\\x00\"; r#\"raw\"#; /* c */ a..=b }";
    let ts = TokenStream::from_str(src).unwrap();
    println!("{}", ts);
    walk(ts.clone(), 0);
    println!("{:?}", ts.clone().into_iter().take(3).collect::<TokenStream>());
    let mut out = TokenStream::new();
    out.extend([TokenTree::from(Ident::new("hello", Span::call_site())), Punct::new('+', Spacing::Alone).into(), Literal::string("a\"b\n").into(), Literal::f64_unsuffixed(1.0).into()]);
    out.extend(TokenStream::from(TokenTree::Group(Group::new(Delimiter::Brace, ts))));
    println!("{}", out);
    println!("{:?}", TokenStream::from_str("( ]").is_err());
    println!("{:?} {}", Ident::new("r", Span::call_site()), Ident::new_raw("type", Span::call_site()));
    println!("{}", Ident::new("a", Span::call_site()) == "a");
}
