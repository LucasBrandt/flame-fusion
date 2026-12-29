mod sub; #[path = "odd/name.rs"] mod renamed;
fn main() {
    println!("{} {} {} {} {} {:?}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"), env!("CARGO_PKG_VERSION_MAJOR"), env!("CARGO_PKG_VERSION_PRE"), env!("CARGO_PKG_AUTHORS"), env!("CARGO_PKG_DESCRIPTION")); println!("{} {} {} {:?} {:?}", env!("CARGO_CRATE_NAME"), env!("CARGO_BIN_NAME"), env!("CARGO_PKG_RUST_VERSION"), option_env!("CARGO_PKG_HOMEPAGE"), option_env!("NOT_THERE_X")); println!("{:?} {:?}", env!("CARGO_PKG_REPOSITORY"), env!("CARGO_PKG_LICENSE"));
    println!("{} {} {}", cfg!(feature = "fancy"), cfg!(feature = "plain"), cfg!(feature = "default"));
    println!("{:?} {:?}", lib_a::features(), lib_d::features()); println!("{}", bee::name()); #[cfg(feature = "fancy")] println!("{}", lib_b::name()); println!("{} {}", module_path!(), file!()); println!("{} {}", sub::here(), renamed::here()); println!("{}", lib_a::COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst)); println!("{} {}", std::any::type_name::<lib_a::T>(), std::any::type_name::<sub::U>()); println!("{}", include_str!("../data.txt").trim()); println!("{:?}", std::env::var("CARGO_PKG_NAME").is_ok()); println!("{} {}", cfg!(debug_assertions), cfg!(test)); println!("{:?}", std::env::args().skip(1).collect::<Vec<_>>()); lib_a::mac!(3, x); println!("{}", lib_b::ed());
    println!("{}", lib_b::old_names());
    // What cargo tells the program when it runs it.
    let mut vars: Vec<_> = std::env::vars().filter(|(k, _)| k.starts_with("CARGO_PKG_")).collect();
    vars.sort();
    println!("{vars:?}");
    println!("{}", std::env::var("CARGO_MANIFEST_DIR").unwrap() == env!("CARGO_MANIFEST_DIR"));
}
