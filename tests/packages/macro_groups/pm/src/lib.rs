use proc_macro::*;
fn show(ts: TokenStream, out: &mut String) {
    for t in ts {
        match t {
            TokenTree::Group(g) => {
                let (a, b) = match g.delimiter() { Delimiter::Parenthesis => ("(", ")"), Delimiter::Brace => ("{", "}"), Delimiter::Bracket => ("[", "]"), Delimiter::None => ("<<", ">>") };
                out.push_str(a);
                out.push(' ');
                show(g.stream(), out);
                out.push_str(b);
            }
            TokenTree::Punct(p) => { out.push(p.as_char()); if p.spacing() == Spacing::Joint { out.push('_'); } }
            t => out.push_str(&t.to_string()),
        }
        out.push(' ');
    }
}
#[proc_macro]
pub fn see(ts: TokenStream) -> TokenStream {
    let mut s = ts.to_string();
    s.push_str("   ||   ");
    show(ts, &mut s);
    TokenStream::from(TokenTree::Literal(Literal::string(&s)))
}
