use proc_macro::*;
fn say(parts: Vec<String>) -> TokenStream { let mut out = String::from("&["); for p in parts { out.push_str(&format!("{:?}, ", p)); } out.push(']'); out.parse().unwrap() }
fn seen(t: &TokenStream) -> String { t.clone().into_iter().map(|t| match t { TokenTree::Punct(p) => format!("{}{:?}", p, p.spacing()), t => t.to_string() }).collect::<Vec<_>>().join("|") }
// Each argument is a stream in brackets; they are put together in several ways.
#[proc_macro] pub fn joined(t: TokenStream) -> TokenStream {
    let parts: Vec<TokenStream> = t.into_iter().map(|t| match t { TokenTree::Group(g) => g.stream(), t => t.into() }).collect();
    let mut out = vec![];
    let mut a = TokenStream::new(); for p in &parts { a.extend(p.clone()); } out.push(format!("{a}   {}", seen(&a)));
    let mut a = TokenStream::new(); a.extend(parts.clone()); out.push(a.to_string());
    let a: TokenStream = parts.iter().cloned().collect(); out.push(a.to_string());
    let mut b = a.clone(); b.extend([a.clone(), a]); out.push(b.to_string());
    let mut a: TokenStream = TokenTree::from(Ident::new("x", Span::call_site())).into(); for p in &parts { a.extend(p.clone()); a.extend([TokenTree::from(Punct::new('<', Spacing::Joint))]); } out.push(format!("{a}   {}", seen(&a)));
    let mut a = parts[0].clone(); a.extend(parts[1].clone().into_iter()); a.extend(parts[1].clone()); a.extend(TokenStream::new()); a.extend(parts[0].clone()); out.push(a.to_string());
    let mut a: TokenStream = "f(a) .b".parse().unwrap(); a.extend(parts[1].clone()); a.extend("(1)+".parse::<TokenStream>()); a.extend("= 2".parse::<TokenStream>()); out.push(a.to_string());
    let g = Group::new(Delimiter::Brace, a); let mut a: TokenStream = parts[0].clone(); a.extend([TokenTree::from(g)]); a.extend(parts[1].clone()); out.push(a.to_string());
    say(out)
}
// The same tokens, put together again from pieces.
#[proc_macro] pub fn again(t: TokenStream) -> TokenStream { let mut out = TokenStream::new(); for t in t { if let TokenTree::Group(g) = t { out.extend(g.stream()); } else { out.extend([t]); } } out }
#[proc_macro] pub fn text(t: TokenStream) -> TokenStream { TokenTree::from(Literal::string(&t.to_string())).into() }
#[proc_macro] pub fn joined_text(t: TokenStream) -> TokenStream { let a: TokenStream = t.into_iter().map(|t| match t { TokenTree::Group(g) => g.stream(), t => t.into() }).collect(); text(a) }
#[proc_macro] pub fn parsed(_: TokenStream) -> TokenStream { let p = |s: &str| s.parse::<TokenStream>().unwrap(); let a: TokenStream = [p("a <"), p("= b"), p("m!(q)"), p("n!(q)"), p("k!"), p("(r)")].into_iter().collect(); text(a) }
