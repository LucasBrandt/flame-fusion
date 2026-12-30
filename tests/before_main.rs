use std::sync::atomic::{AtomicU32, Ordering};
static N: AtomicU32 = AtomicU32::new(1);
mod early { #[cfg_attr(target_vendor = "apple", unsafe(link_section = "__DATA,__mod_init_func,mod_init_funcs"))] #[cfg_attr(target_os = "linux", unsafe(link_section = ".init_array"))] #[used] static C: extern "C" fn() = first; extern "C" fn first() { println!("first"); super::N.fetch_add(4, std::sync::atomic::Ordering::Relaxed); } }
fn main() { println!("main {}", N.load(Ordering::Relaxed)); }
#[test] fn t() { assert_eq!(N.load(Ordering::Relaxed), 5); }
