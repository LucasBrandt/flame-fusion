extern crate proc_macro;
use proc_macro::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};

/// Says what it was given, tree by tree.
fn describe(ts: TokenStream, out: &mut String) {
    for t in ts {
        match t {
            TokenTree::Group(g) => {
                out.push_str(&format!("{:?}<", g.delimiter()));
                describe(g.stream(), out);
                out.push_str("> ");
            }
            TokenTree::Ident(i) => out.push_str(&format!("i:{} ", i)),
            TokenTree::Punct(p) => out.push_str(&format!("{}{} ", p, if p.spacing() == Spacing::Joint { "+" } else { "" })),
            TokenTree::Literal(l) => out.push_str(&format!("l:{} ", l)),
        }
    }
}

#[proc_macro]
pub fn trees(input: TokenStream) -> TokenStream {
    let mut out = String::new();
    describe(input, &mut out);
    TokenTree::Literal(Literal::string(out.trim_end())).into()
}

#[proc_macro]
pub fn text(input: TokenStream) -> TokenStream {
    TokenStream::from(TokenTree::from(Literal::string(&input.to_string())))
}

#[proc_macro]
pub fn rebuilt(input: TokenStream) -> TokenStream {
    let again: TokenStream = input.into_iter().collect();
    TokenStream::from(TokenTree::from(Literal::string(&again.to_string())))
}

// Every constructor there is, as text.
#[proc_macro]
pub fn literals(_: TokenStream) -> TokenStream {
    let list = vec![
        Literal::u8_suffixed(7), Literal::i32_unsuffixed(-5), Literal::u128_suffixed(u128::MAX), Literal::i128_suffixed(i128::MIN),
        Literal::usize_unsuffixed(9), Literal::isize_suffixed(-1), Literal::f32_suffixed(1.0), Literal::f32_unsuffixed(1.0), Literal::f64_unsuffixed(-0.5),
        Literal::f64_suffixed(1e30), Literal::f64_unsuffixed(1e-7), Literal::string("it's \"quoted\"\n\u{1}\u{301}é\0"), Literal::character('\''), Literal::character('"'),
        Literal::byte_character(b'\''), Literal::byte_character(200), Literal::byte_string(b"a\"b'\0\xff\n"), Literal::c_string(c"it's \"c\""),
    ];
    let text: Vec<String> = list.iter().map(|l| l.to_string()).collect();
    TokenTree::Literal(Literal::string(&text.join(" | "))).into()
}

#[proc_macro]
pub fn numbers(_: TokenStream) -> TokenStream {
    let mut out = Vec::new();
    for l in [Literal::i32_unsuffixed(-5), Literal::i64_suffixed(-7), Literal::u8_suffixed(200), Literal::f32_suffixed(-2.5)] {
        out.push(TokenTree::from(l));
        out.push(TokenTree::from(Punct::new(',', Spacing::Alone)));
    }
    TokenTree::Group(Group::new(Delimiter::Parenthesis, out.into_iter().collect())).into()
}

// Names from call_site see and are seen by the caller; those from mixed_site are the macro's own.
#[proc_macro]
pub fn hygiene(input: TokenStream) -> TokenStream {
    let mut it = input.into_iter();
    let Some(TokenTree::Ident(name)) = it.next() else { panic!("a name, please") };
    let text = name.to_string();
    let bind = |span: Span, value: i32| -> Vec<TokenTree> {
        vec![
            Ident::new("let", Span::call_site()).into(),
            Ident::new(&text, span).into(),
            Punct::new('=', Spacing::Alone).into(),
            Literal::i32_unsuffixed(value).into(),
            Punct::new(';', Spacing::Alone).into(),
        ]
    };
    let mut out = TokenStream::new();
    out.extend(bind(Span::call_site(), 1));
    out.extend(bind(Span::mixed_site(), 2));
    out.extend(bind(name.span().resolved_at(Span::mixed_site()), 3));
    let mut show: TokenStream = "println!".parse().unwrap();
    let args: TokenStream = vec![
        TokenTree::from(Literal::string("{} {}")),
        Punct::new(',', Spacing::Alone).into(),
        Ident::new(&text, Span::mixed_site()).into(),
        Punct::new(',', Spacing::Alone).into(),
        Ident::new(&text, Span::call_site()).into(),
    ].into_iter().collect();
    show.extend([TokenTree::from(Group::new(Delimiter::Parenthesis, args)), Punct::new(';', Spacing::Alone).into()]);
    out.extend(show);
    out
}

#[proc_macro]
pub fn parsed(input: TokenStream) -> TokenStream {
    let text = input.to_string();
    let good = "fn f() -> u8 { b'x' }".parse::<TokenStream>().is_ok();
    let one = "-1.5f32".parse::<Literal>().map(|l| l.to_string()).unwrap_or_default();
    let two = "1 2".parse::<Literal>().is_ok();
    format!("({:?}, {}, {:?}, {}, {})", text, good, one, two, proc_macro::is_available()).parse().unwrap()
}

#[proc_macro]
pub fn place(input: TokenStream) -> TokenStream {
    let list: Vec<TokenTree> = input.into_iter().collect();
    let text: Vec<String> = list.iter().map(|t| {
        let s = t.span();
        format!("{}:{}-{}:{} {:?} {}", s.line(), s.column(), s.end().line(), s.end().column(), s.source_text().unwrap(), s.file())
    }).collect();
    TokenTree::from(Literal::string(&text.join("\n"))).into()
}

// Counts its own calls, and looks at the crate it is used in.
#[proc_macro]
pub fn count(_: TokenStream) -> TokenStream {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let n = CALLS.fetch_add(1, Ordering::SeqCst);
    format!("\"call {} from {} {}\"", n, std::env::var("CARGO_PKG_NAME").unwrap(), std::env::var("CARGO_PKG_VERSION").unwrap()).parse().unwrap()
}

struct Shape {
    name: Ident,
    fields: Vec<(Ident, String, Option<String>)>,
}

fn shape(input: TokenStream) -> Shape {
    let mut it = input.into_iter().peekable();
    let mut name = None;
    let mut fields = Vec::new();
    while let Some(t) = it.next() {
        match t {
            TokenTree::Punct(p) if p.as_char() == '#' => {
                it.next();
            }
            TokenTree::Ident(i) if i.to_string() == "struct" => {
                if let Some(TokenTree::Ident(n)) = it.next() {
                    name = Some(n);
                }
            }
            TokenTree::Group(g) if g.delimiter() == Delimiter::Brace => fields = read_fields(g.stream()),
            _ => {}
        }
    }
    Shape { name: name.expect("only structs have a shape"), fields }
}

fn read_fields(ts: TokenStream) -> Vec<(Ident, String, Option<String>)> {
    let mut out = Vec::new();
    let mut label = None;
    let mut it = ts.into_iter().peekable();
    while let Some(t) = it.next() {
        match t {
            TokenTree::Punct(p) if p == '#' => {
                if let Some(TokenTree::Group(g)) = it.next() {
                    let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                    match (&inner[0], inner.get(1)) {
                        (TokenTree::Ident(i), Some(TokenTree::Group(v))) if i.to_string() == "label" => label = Some(v.stream().to_string()),
                        (TokenTree::Ident(i), _) if i.to_string() == "doc" => label = Some(inner[2].to_string()),
                        _ => {}
                    }
                }
            }
            TokenTree::Ident(i) if i.to_string() != "pub" => {
                it.next();
                let mut ty = Vec::new();
                while let Some(t) = it.next_if(|t| !matches!(t, TokenTree::Punct(p) if p.as_char() == ',')) {
                    ty.push(t);
                }
                it.next();
                let ty: TokenStream = ty.into_iter().collect();
                out.push((i, ty.to_string(), label.take()));
            }
            _ => {}
        }
    }
    out
}

#[proc_macro_derive(Describe, attributes(label))]
pub fn derive_describe(input: TokenStream) -> TokenStream {
    let s = shape(input);
    let mut body = String::new();
    for (name, ty, label) in &s.fields {
        let label = label.clone().unwrap_or_else(|| format!("{:?}", name.to_string()));
        body.push_str(&format!("out.push(format!(\"{{}}: {} = {{:?}}\", {}, self.{}));", ty, label, name));
    }
    format!("impl Describe for {} {{ fn describe(&self) -> Vec<String> {{ let mut out = Vec::new(); {} out }} }}", s.name, body).parse().unwrap()
}

#[proc_macro_derive(Fields)]
pub fn derive_fields(input: TokenStream) -> TokenStream {
    let text = input.to_string().contains("gone");
    let s = shape(input);
    format!("impl {} {{ pub const FIELDS: usize = {}; pub const GONE: bool = {}; }}", s.name, s.fields.len(), text).parse().unwrap()
}

// `#[twice]` runs a function's body two times; `#[twice(name)]` also gives it a second name.
#[proc_macro_attribute]
pub fn twice(args: TokenStream, item: TokenStream) -> TokenStream {
    let mut trees: Vec<TokenTree> = item.into_iter().collect();
    let Some(TokenTree::Group(body)) = trees.pop() else { panic!("no body") };
    let mut double = TokenStream::from(TokenTree::Group(body.clone()));
    double.extend([TokenTree::Punct(Punct::new(';', Spacing::Alone))]);
    double.extend(TokenStream::from(TokenTree::Group(body)));
    trees.push(Group::new(Delimiter::Brace, double).into());
    let mut out: TokenStream = trees.iter().cloned().collect();
    if let Some(TokenTree::Ident(new)) = args.into_iter().next() {
        let at = trees.iter().position(|t| t.to_string() == "fn").unwrap() + 1;
        trees[at] = new.into();
        out.extend(trees);
    }
    out
}

#[proc_macro_attribute]
pub fn keep(_: TokenStream, item: TokenStream) -> TokenStream {
    item
}

#[proc_macro_attribute]
pub fn remove(_: TokenStream, _: TokenStream) -> TokenStream {
    TokenStream::new()
}
