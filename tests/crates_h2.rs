struct Q { r#gen: i32, r#type: u8 } impl Q { fn r#gen(&self) -> i32 { self.gen + self.r#gen } fn r#match(&self) -> u8 { self.r#type } fn set(mut self, r#in: i32) -> Self { self.gen = r#in; self } }
macro_rules! m { ($i:ident) => { stringify!($i) }; }
fn main() { let q = Q { gen: 2, r#type: 4 }; println!("{} {} {}", q.gen(), q.r#match(), q.set(5).r#gen()); let r#fn = 3; println!("{} {}", r#fn, m!(r#fn)); let r#abc = 1; println!("{}", abc); #[derive(Debug)] struct R { r#struct: i32 } println!("{:?}", R { r#struct: 1 }); }
