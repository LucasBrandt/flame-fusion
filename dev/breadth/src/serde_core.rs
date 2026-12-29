//# serde_core = "1"
//# serde_json = "1"
use serde_core::{de::{self, SeqAccess, Visitor}, ser::SerializeStruct, Deserialize, Deserializer, Serialize, Serializer};
#[derive(Debug, PartialEq)]
struct P { x: i32, y: i32 }
impl Serialize for P {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut st = s.serialize_struct("P", 2)?;
        st.serialize_field("x", &self.x)?;
        st.serialize_field("y", &self.y)?;
        st.end()
    }
}
struct V;
impl<'de> Visitor<'de> for V {
    type Value = P;
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("two numbers") }
    fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<P, A::Error> {
        let x = a.next_element()?.ok_or_else(|| de::Error::invalid_length(0, &self))?;
        let y = a.next_element()?.ok_or_else(|| de::Error::invalid_length(1, &self))?;
        Ok(P { x, y })
    }
}
impl<'de> Deserialize<'de> for P {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<P, D::Error> { d.deserialize_tuple(2, V) }
}
fn main() {
    println!("{}", serde_json::to_string(&P { x: 1, y: -2 }).unwrap());
    println!("{:?}", serde_json::from_str::<P>("[3, 4]"));
    println!("{}", serde_json::from_str::<P>("[3]").unwrap_err());
    println!("{}", serde_json::from_str::<P>("true").unwrap_err());
}
