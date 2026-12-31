use proc_macro::*;
fn string(s: &str) -> TokenStream { TokenTree::from(Literal::string(s)).into() }
fn seen(t: TokenStream) -> String { t.into_iter().map(|t| match t { TokenTree::Group(g) => format!("{:?}<{}>", g.delimiter(), seen(g.stream())), TokenTree::Punct(p) => format!("{}{:?}", p, p.spacing()), t => t.to_string() }).collect::<Vec<_>>().join("|") }
#[proc_macro] pub fn text(t: TokenStream) -> TokenStream { string(&t.to_string()) }
// Together, one by one, in a group, and all that but once more in a stream.
#[proc_macro] pub fn texts(t: TokenStream) -> TokenStream {
    let trees: TokenStream = t.clone().into_iter().collect();
    let two: TokenStream = [t.clone(), t.clone()].into_iter().collect();
    let empty = TokenTree::from(Group::new(Delimiter::None, TokenStream::new()));
    let made: TokenStream = [empty.clone(), Ident::new("a", Span::call_site()).into(), empty.clone(), empty.clone(), Punct::new(',', Spacing::Alone).into(), empty].into_iter().collect();
    let mut after = t.clone(); after.extend(made.clone());
    string(&format!("[{t}] [{trees}] [{two}] [{}] [{made}] [{after}]\n{}", TokenTree::from(Group::new(Delimiter::Brace, t.clone())), seen(t.clone())))
}
#[proc_macro] pub fn same(t: TokenStream) -> TokenStream { t }
#[proc_macro] pub fn anew(t: TokenStream) -> TokenStream { fn all(t: TokenStream) -> TokenStream { t.into_iter().map(|t| match t { TokenTree::Group(g) => Group::new(g.delimiter(), all(g.stream())).into(), t => t }).collect() } all(t) }
#[proc_macro_derive(Show, attributes(x))] pub fn show(t: TokenStream) -> TokenStream { format!("const _: () = (); impl Shown for T {{ const TEXT: &'static str = {:?}; }}", format!("{t} {}", seen(t.clone()))).parse().unwrap() }
#[proc_macro_attribute] pub fn attr(a: TokenStream, t: TokenStream) -> TokenStream { let mut out: TokenStream = format!("pub const ATTR: &str = {:?};", format!("[{a}] [{t}] {} {}", seen(a.clone()), seen(t.clone()))).parse().unwrap(); out.extend(t); out }
