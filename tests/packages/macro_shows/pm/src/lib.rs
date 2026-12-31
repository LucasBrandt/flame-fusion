use proc_macro::*;
use std::str::FromStr;
fn say(parts: Vec<String>) -> TokenStream { let mut out = String::from("&["); for p in parts { out.push_str(&format!("{:?}, ", p)); } out.push(']'); out.parse().unwrap() }
fn strip(s: String) -> String { let mut o = String::new(); let mut rest = s.as_str(); while let Some(i) = rest.find("span: #") { o.push_str(&rest[..i]); let r = &rest[i..]; let j = r.find(')').unwrap(); rest = &r[j + 1..]; } o.push_str(rest); o }
#[proc_macro] pub fn show(t: TokenStream) -> TokenStream { say(vec![t.to_string(), strip(format!("{:?}", t)), t.into_iter().map(|x| format!("{}|", x)).collect()]) }
#[proc_macro] pub fn rebuilt(t: TokenStream) -> TokenStream { let v: Vec<TokenTree> = t.clone().into_iter().collect(); let r: TokenStream = v.into_iter().collect(); say(vec![r.to_string(), strip(format!("{:#?}", r.into_iter().next()))]) }
#[proc_macro] pub fn literals(_t: TokenStream) -> TokenStream {
  let l = vec![Literal::string("a\"b\n\t\\é\u{301}\u{1F600}\0'\u{200b}"), Literal::character('\''), Literal::character('"'), Literal::character('\u{301}'), Literal::character('é'), Literal::byte_string(b"a\xff\0\"'\n"), Literal::byte_character(b'\''), Literal::byte_character(b'"'), Literal::u8_suffixed(3), Literal::i64_unsuffixed(-5), Literal::i128_suffixed(i128::MIN), Literal::f64_unsuffixed(1.0), Literal::f64_unsuffixed(1e30), Literal::f64_unsuffixed(1e-7), Literal::f32_suffixed(0.1), Literal::f64_suffixed(-2.5), Literal::f32_unsuffixed(16777216.0), Literal::c_string(c"q\"\xff"), Literal::usize_suffixed(9)];
  let mut v: Vec<String> = l.iter().map(|x| x.to_string()).collect(); v.extend(l.iter().map(|x| strip(format!("{:?}", x))));
  for s in ["1", "-1", "1.5f32", "\"x\"", "r#\"x\"#", "'a'", "b\"q\"", "- 1", "a", "", "1 2", " 1", "0x1Fu8", "1_000", "true", "1e5", "1.", "b'x'", "c\"z\""] { v.push(format!("{s} {:?}", Literal::from_str(s).map(|l| strip(format!("{l} {l:?}"))).map_err(|e| e.to_string()))); }
  for s in ["a + b", "fn f() { 1 }", "(", ")", "a::<B>", "&&x || !y", "'a 'b' \"s\"", "/* c */ a // d\n b", "#[x] #![y]", "a.0.1 1.0.2", "$x", "r#type r#foo", "..= ... <<= ->", ""] { v.push(format!("{s:?} {:?}", TokenStream::from_str(s).map(|t| format!("{t} / {}", strip(format!("{t:?}")))).map_err(|e| format!("{e} {e:?}")))); }
  say(v) }
fn tried<T>(f: impl FnOnce() -> T) -> Option<String> { std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).err().map(|e| e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()) }
#[proc_macro] pub fn built(t: TokenStream) -> TokenStream {
  let sp = Span::call_site(); let mut v = vec![]; let id = Ident::new("foo", sp); let raw = Ident::new_raw("fn", sp); v.push(format!("{id} {raw} {:?}", id.to_string() == "foo")); let mut p = vec![];
  for c in ["+", "=", "1a", "a b", "", "r#fn", "_", "é", "self"] { p.push(tried(|| Ident::new(c, sp))); } p.push(tried(|| Ident::new_raw("self", sp))); p.push(tried(|| Punct::new('a', Spacing::Alone))); p.push(tried(|| Punct::new('(', Spacing::Alone))); p.push(tried(|| Literal::f64_unsuffixed(f64::NAN))); p.push(tried(|| Literal::f32_suffixed(f32::INFINITY))); v.push(format!("{p:?}"));
  let mut s = TokenStream::new(); s.extend([TokenTree::from(id.clone()), Punct::new('+', Spacing::Joint).into(), Punct::new('=', Spacing::Alone).into(), Literal::u8_unsuffixed(1).into(), Punct::new(';', Spacing::Alone).into(), Punct::new('-', Spacing::Joint).into(), Punct::new('>', Spacing::Alone).into(), Punct::new('\'', Spacing::Joint).into(), id.clone().into(), Punct::new('&', Spacing::Joint).into(), id.clone().into()]); v.push(s.to_string()); for d in [Delimiter::Parenthesis, Delimiter::Brace, Delimiter::Bracket, Delimiter::None] { let g = Group::new(d, s.clone()); v.push(g.to_string()); v.push(Group::new(d, TokenStream::new()).to_string()); }
  v.push(format!("{} {} {:?}", s.is_empty(), TokenStream::new().is_empty(), TokenStream::new().to_string())); let mut it = t.clone().into_iter(); v.push(format!("{:?} {:?}", it.size_hint(), it.nth(1).map(|x| x.to_string()))); v.push(it.collect::<TokenStream>().to_string());
  for x in t.clone() { let s = x.span(); v.push(format!("{} {} {}..{} {:?} {:?}", x, s.line(), s.column(), s.end().column(), s.source_text(), s.file())); } say(v) }
#[proc_macro_attribute] pub fn attr(a: TokenStream, b: TokenStream) -> TokenStream { let s = format!("const ATTR: &[&str] = &[{:?}, {:?}, {:?}];", a.to_string(), b.to_string(), strip(format!("{:?}", a))); let mut o: TokenStream = s.parse().unwrap(); o.extend(b); o }
#[proc_macro_derive(Dv, attributes(dv))] pub fn dv(b: TokenStream) -> TokenStream { format!("const DERIVE: &[&str] = &[{:?}, {:?}];", b.to_string(), b.into_iter().map(|t| match t { TokenTree::Group(g) => format!("G{:?}", g.delimiter()), TokenTree::Ident(i) => format!("I{i}"), TokenTree::Punct(p) => format!("P{}{:?}", p.as_char(), p.spacing()), TokenTree::Literal(l) => format!("L{l}") }).collect::<Vec<_>>().join(",")).parse().unwrap() }

// Fails unless the attributes left on the item are the ones it was told of.
#[proc_macro_attribute]
pub fn sees(want: proc_macro::TokenStream, item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let text = item.to_string();
    let have = ["test", "should_panic"].into_iter().filter(|a| text.contains(&format!("#[{a}"))).collect::<Vec<_>>().join(", ");
    assert_eq!(want.to_string(), have);
    item
}

// Fails if there is any derive left, and gives a type without fields other brackets.
#[proc_macro_attribute]
pub fn no_derive(ends: proc_macro::TokenStream, item: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let text = item.to_string();
    assert!(!text.contains("derive"), "{text}");
    if ends.is_empty() { item } else { format!("{}{}", text.trim_end_matches(';'), ends).parse().unwrap() }
}

// Gives what it is told instead of the item.
#[proc_macro_attribute]
pub fn instead(new: proc_macro::TokenStream, _: proc_macro::TokenStream) -> proc_macro::TokenStream {
    new
}
