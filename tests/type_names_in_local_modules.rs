use std::any::type_name;
pub mod outer { pub mod r#type { pub struct A; pub fn at() -> &'static str { module_path!() } pub mod gen { pub fn at() -> &'static str { concat!(module_path!(), "!") } } } }
struct S;
trait T { fn f() -> &'static str; }
impl T for S { fn f() -> &'static str { mod inn { pub struct In; pub fn at() -> &'static str { module_path!() } } struct Direct; let _ = type_name::<Direct>(); format!("{} {} {}", inn::at(), type_name::<inn::In>(), type_name::<Direct>()).leak() } }
impl S { fn g(&self) -> String { mod inn { pub struct In; } struct Direct; format!("{} {}", type_name::<inn::In>(), type_name::<Direct>()) } }
fn main() {
    println!("{} {}", outer::r#type::at(), outer::r#type::gen::at());
    println!("{}", type_name::<outer::r#type::A>());
    mod here { pub struct X; pub mod deep { pub struct Y; pub fn f() -> &'static str { struct Z; super::super::type_name::<Z>() } } }
    println!("{} {} {}", type_name::<here::X>(), type_name::<here::deep::Y>(), here::deep::f());
    { mod block { pub struct B; } println!("{}", type_name::<block::B>()); }
    let c = || { mod inclos { pub struct B; } struct D; println!("{} {}", type_name::<inclos::B>(), type_name::<D>()); }; c();
    println!("{} {}", S::f(), S.g());
}
