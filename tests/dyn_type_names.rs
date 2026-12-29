trait Tree { type Value; } struct S<T: ?Sized>(std::marker::PhantomData<T>); trait Q<K> { type A; type B; }
fn main() { println!("{}", std::any::type_name::<S<dyn Tree<Value = u8>>>()); println!("{}", std::any::type_name::<Box<dyn Q<u8, B = u8, A = char>>>()); 
println!("{}", std::any::TypeId::of::<S<dyn Tree<Value = u8>>>() == std::any::TypeId::of::<S<dyn Tree<Value = u16>>>()); }
