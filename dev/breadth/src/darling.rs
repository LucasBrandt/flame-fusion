//# darling = "0.24"
//# syn = "3"
use darling::{ast, FromDeriveInput, FromField, FromMeta};
#[derive(Debug, FromMeta)]
struct Volume { level: u32, #[darling(default)] label: Option<String> }
#[derive(Debug, FromField)]
#[darling(attributes(lorem))]
struct Field { ident: Option<syn::Ident>, #[darling(default)] skip: bool }
#[derive(Debug, FromDeriveInput)]
#[darling(attributes(lorem), supports(struct_named))]
struct Opts { ident: syn::Ident, data: ast::Data<(), Field>, volume: Volume, #[darling(rename = "n")] num: i64 }
fn main() {
    let di = syn::parse_str("#[lorem(n = 3, volume(level = 5, label = \"x\"))] struct A { #[lorem(skip)] a: u8, b: u8 }").unwrap();
    let o = Opts::from_derive_input(&di).unwrap();
    println!("{} {:?} {}", o.ident, o.volume, o.num);
    for f in o.data.take_struct().unwrap().fields {
        println!("{} {}", f.ident.unwrap(), f.skip);
    }
    let di = syn::parse_str("#[lorem(volumee(level = 5), n = \"a\")] struct A { b: u8 }").unwrap();
    println!("{}", Opts::from_derive_input(&di).unwrap_err());
    let di = syn::parse_str("#[lorem(n = 3)] enum A { B }").unwrap();
    println!("{}", Opts::from_derive_input(&di).unwrap_err());
}
