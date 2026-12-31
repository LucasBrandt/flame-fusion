use proc_macro::*;
fn seen(t: &TokenStream) -> String { t.clone().into_iter().map(|t| match t { TokenTree::Punct(p) => format!("{}{:?}", p, p.spacing()), t => t.to_string() }).collect::<Vec<_>>().join("|") }
// Each argument is a stream in brackets. What do the trees say of what comes next, once they are together?
#[proc_macro] pub fn spacing(t: TokenStream) -> TokenStream {
    let parts: Vec<TokenStream> = t.into_iter().map(|t| match t { TokenTree::Group(g) => g.stream(), t => t.into() }).collect();
    let mut out = String::new();
    let mut a = TokenStream::new(); for p in &parts { a.extend(p.clone()); } out += &format!("{}  {a}\n", seen(&a));
    let a: TokenStream = parts.iter().cloned().collect(); out += &format!("{}\n", seen(&a));
    let mut b = TokenStream::new(); for p in &parts { b.extend(p.clone().into_iter()); } out += &format!("{}  {b}\n", seen(&b));
    let mut b = parts[0].clone(); for p in &parts[1..] { b.extend(p.clone().into_iter()); } out += &format!("{}  {b}\n", seen(&b));
    let b: TokenStream = a.into_iter().collect(); out += &format!("{}  {b}", seen(&b));
    TokenTree::from(Literal::string(&out)).into()
}
#[proc_macro] pub fn parsed(_: TokenStream) -> TokenStream {
    let mut out = String::new();
    for (a, b) in [("a <", "= b"), ("a <", "=b"), ("a.", ". b"), ("a <<", "= b"), ("a <", "<= b"), ("&&", "&"), ("+", "+"), ("a..", "=b"), ("a &<", "= b"), ("a =", "=> b"), ("a -", "> b")] {
        let mut s: TokenStream = a.parse().unwrap(); s.extend(b.parse::<TokenStream>()); out += &format!("{}  {s}\n", seen(&s));
    }
    TokenTree::from(Literal::string(&out)).into()
}
