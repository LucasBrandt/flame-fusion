//# toml_edit = "0.25"
use toml_edit::{value, Array, DocumentMut};
fn main() {
    let toml = "\"hello\" = 'toml!' # comment\n['a'.b]\nx = 1\n";
    let mut doc = toml.parse::<DocumentMut>().expect("invalid doc");
    assert_eq!(doc.to_string(), toml);
    doc["a"]["b"]["c"] = value(3);
    doc["a"]["b"]["d"] = value(Array::from_iter([1, 2]));
    print!("{doc}");
    println!("{:?} {:?}", doc["hello"].as_str(), doc.get("none").is_none());
    println!("{}", "a = [1,".parse::<DocumentMut>().unwrap_err());
}
