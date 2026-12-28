use quote::ToTokens;
use syn::{parse_str, Data, DeriveInput, Expr, File, Fields, Item, Type};
fn main() {
    let d: DeriveInput = parse_str("#[repr(C)] pub struct Point<T: Copy, const N: usize> where T: Clone { pub x: T, #[serde(rename = \"why\")] y: Option<Vec<[u8; N]>> }").unwrap();
    println!("{} {}", d.ident, d.generics.params.len());
    let (i, t, w) = d.generics.split_for_impl();
    println!("{} | {} | {}", i.to_token_stream(), t.to_token_stream(), w.to_token_stream());
    if let Data::Struct(s) = &d.data {
        if let Fields::Named(f) = &s.fields {
            for f in &f.named {
                println!("{:?}: {} {}", f.ident.as_ref().map(|i| i.to_string()), f.ty.to_token_stream(), f.attrs.len());
            }
        }
    }
    println!("{}", d.to_token_stream());
    let e: Expr = parse_str("a + b * c.d(1, |x| x? + 2)[3] as u8 == if let Some(y) = z { y } else { return 1 }").unwrap();
    println!("{}", e.to_token_stream());
    println!("{:#?}", parse_str::<Type>("&'a mut dyn Fn(u8) -> T").unwrap());
    let f: File = parse_str("use a::{b, c as d}; fn main() { let x = 1; for i in 0..10 { println!(\"{}\", i); } } enum E { A = 1, B(u8), C { x: u8 } }").unwrap();
    for i in &f.items {
        println!("{}", match i { Item::Use(_) => "use", Item::Fn(_) => "fn", Item::Enum(_) => "enum", _ => "?" });
    }
    println!("{}", parse_str::<Type>("Vec<").err().unwrap());
}
