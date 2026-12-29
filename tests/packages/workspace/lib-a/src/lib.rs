pub fn features() -> Vec<&'static str> { let mut v = vec![]; #[cfg(feature = "one")] v.push("1"); if cfg!(feature = "two") { v.push("2"); } #[cfg(feature = "three")] v.push("3"); #[cfg(feature = "four")] v.push("4"); #[cfg(any(feature = "five", test))] v.push("5"); v }
pub static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(5); pub struct T;
#[macro_export] macro_rules! mac { ($e:expr, $i:ident) => { println!("{} {} {} {}", $e, stringify!($i), $crate::features().len(), module_path!()) } }
