use proc_macro::TokenStream;

// What a macro makes up is read in the edition of the macro.
#[proc_macro]
pub fn tokens(_: TokenStream) -> TokenStream {
    let count = |s: &str| s.parse::<TokenStream>().unwrap().into_iter().count();
    format!("[{}, {}, {}, {}]", count("c\"x\""), count("cr\"x\""), count("b\"x\""), count("'r#a")).parse().unwrap()
}

#[proc_macro]
pub fn kinds(_: TokenStream) -> TokenStream {
    "macro_rules! kind { ($_e:expr) => { \"an expression\" }; ($($t:tt)*) => { \"something else\" } }
     macro_rules! home { () => { $crate::here() } }".parse().unwrap()
}

#[proc_macro]
pub fn boxed_slice(_: TokenStream) -> TokenStream {
    "{ let mut kinds = Vec::new(); let all: Box<[u8]> = vec![1u8, 2].into(); for x in all.into_iter() { kinds.push(size(x)); } kinds }".parse().unwrap()
}

#[proc_macro]
pub fn caught(input: TokenStream) -> TokenStream {
    let e = input.to_string();
    format!("{{ let c = move || {{ let _x = {e}.1; }}; c(); size_of_val(&c) }}").parse().unwrap()
}
