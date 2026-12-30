trait As<T> { fn cast(self) -> T; }
macro_rules! cast_into { ($ty:ty) => { cast_into!($ty; u8, u16, u32, u64, i32); }; ($ty:ty; $($into:ty),*) => {$( impl As<$into> for $ty { fn cast(self) -> $into { #[cfg(not(feature = "compiler-builtins"))] debug_assert!(<$into>::try_from(self).is_ok(), "failed cast from {self}"); self as $into } } )*}; }
cast_into!(u32); cast_into!(u64);
fn f<T: As<U>, U>(t: T) -> U { t.cast() }
fn main() { let x: u8 = f(200u64); println!("{x} {}", f::<u32, i32>(5)); println!("{:?}", std::panic::catch_unwind(|| f::<u32, u8>(300)).is_err()); let y: u32 = 7u32.cast(); println!("{y}"); }
