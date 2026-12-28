use proc_macro::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};

#[proc_macro]
pub fn boom(input: TokenStream) -> TokenStream {
    panic!("boom: {}", input);
}

#[proc_macro_attribute]
pub fn sour(_: TokenStream, _: TokenStream) -> TokenStream {
    None::<TokenStream>.expect("nothing\nat all")
}

#[proc_macro_derive(Bitter)]
pub fn bitter(_: TokenStream) -> TokenStream {
    let list: Vec<i32> = Vec::new();
    let _ = list[3];
    TokenStream::new()
}

// `::core::compile_error! { "text" }`, pointing at `span`.
fn error(text: &str, span: Span) -> TokenStream {
    let mut out = Vec::new();
    for word in ["core", "compile_error"] {
        out.push(TokenTree::Punct(Punct::new(':', Spacing::Joint)));
        out.push(TokenTree::Punct(Punct::new(':', Spacing::Alone)));
        out.push(TokenTree::Ident(Ident::new(word, span)));
    }
    out.push(TokenTree::Punct(Punct::new('!', Spacing::Alone)));
    let text = TokenTree::Literal(Literal::string(text));
    out.push(TokenTree::Group(Group::new(Delimiter::Brace, text.into())));
    for t in out.iter_mut() {
        t.set_span(span);
    }
    out.into_iter().collect()
}

#[proc_macro]
pub fn no_numbers(input: TokenStream) -> TokenStream {
    for t in input {
        if let TokenTree::Literal(l) = &t {
            return error(&format!("{} is a number", l), l.span());
        }
    }
    TokenStream::new()
}

#[proc_macro_derive(Never)]
pub fn never(input: TokenStream) -> TokenStream {
    error("cannot be derived", input.into_iter().nth(1).unwrap().span())
}

#[proc_macro]
pub fn stale(_: TokenStream) -> TokenStream {
    "let x: u8 = missing;".parse().unwrap()
}
