use proc_macro::TokenStream;

// `#[shown(NAME)]` leaves the item as it is, and a constant with what it looked like.
#[proc_macro_attribute]
pub fn shown(name: TokenStream, item: TokenStream) -> TokenStream {
    let mut out: TokenStream = format!("pub const {name}: &str = {:?};", item.to_string()).parse().unwrap();
    out.extend(item);
    out
}

// The same, `SHOWN` of the type.
#[proc_macro_derive(Shown)]
pub fn shown_type(item: TokenStream) -> TokenStream {
    let text = item.to_string();
    let name = text.split_once("struct").unwrap().1.trim_start().split(|c: char| !c.is_alphanumeric()).next().unwrap().to_string();
    format!("impl {name} {{ pub const SHOWN: &str = {text:?}; }}").parse().unwrap()
}

// Writes the module itself: `made!("file.rs" name)`.
#[proc_macro]
pub fn made(input: TokenStream) -> TokenStream {
    let text = input.to_string();
    let (file, name) = text.rsplit_once(' ').unwrap();
    format!("#[path = {file}] mod {name};").parse().unwrap()
}

// `mod moved;` is in `part/one.rs`, whatever else its `#[path]` says.
#[proc_macro_attribute]
pub fn elsewhere(_: TokenStream, item: TokenStream) -> TokenStream {
    assert_eq!(item.to_string(), "#[path = \"nowhere.rs\"] mod moved;");
    "#[path = \"part/one.rs\"] mod moved;".parse().unwrap()
}
