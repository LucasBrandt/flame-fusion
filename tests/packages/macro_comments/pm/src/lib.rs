use proc_macro::*;
fn say(parts: Vec<String>) -> TokenStream { let mut out = String::from("&["); for p in parts { out.push_str(&format!("{:?}, ", p)); } out.push(']'); out.parse().unwrap() }
fn all(t: TokenStream) -> Vec<String> {
    let v: Vec<TokenTree> = t.clone().into_iter().collect();
    let r: TokenStream = v.into_iter().collect();
    let mut twice = t.clone(); twice.extend(t.clone());
    let mut two: TokenStream = "a b".parse().unwrap(); two.extend("c d".parse::<TokenStream>().unwrap()); two.extend("; e".parse::<TokenStream>());
    vec![t.to_string(), r.to_string(), twice.to_string(), two.to_string(), t.into_iter().map(|x| format!("{x}|")).collect()]
}
#[proc_macro] pub fn show(t: TokenStream) -> TokenStream { say(all(t)) }
#[proc_macro_derive(Dv, attributes(dv))] pub fn dv(b: TokenStream) -> TokenStream { let s: String = all(b).iter().map(|s| format!("{s:?}, ")).collect(); format!("const DERIVE: &[&str] = &[{s}];").parse().unwrap() }
#[proc_macro_attribute] pub fn attr(_: TokenStream, b: TokenStream) -> TokenStream { let s: String = all(b.clone()).iter().map(|s| format!("{s:?}, ")).collect(); let mut o: TokenStream = format!("const ATTR: &[&str] = &[{s}];").parse().unwrap(); o.extend(b); o }
