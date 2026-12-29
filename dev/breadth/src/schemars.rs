//# schemars = "1"
//# serde_json = "1"
use schemars::{schema_for, JsonSchema};
#[derive(JsonSchema)]
#[allow(dead_code)]
/// A thing.
pub struct MyStruct { pub my_int: i32, pub my_nullable_enum: Option<MyEnum>, #[schemars(range(min = 1, max = 5))] n: u8, tags: Vec<String> }
#[derive(JsonSchema)]
#[allow(dead_code)]
pub enum MyEnum { StringNewType(String), StructVariant { floats: Vec<f32> }, Unit }
fn main() {
    println!("{}", serde_json::to_string_pretty(&schema_for!(MyStruct)).unwrap());
}
