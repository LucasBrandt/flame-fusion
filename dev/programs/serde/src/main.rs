use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
struct Point { x: i32, y: i32 }
#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
struct Config {
    user_name: String,
    #[serde(default)]
    retry_count: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    nick: Option<String>,
    points: Vec<Point>,
    extra: BTreeMap<String, f64>,
    kind: Kind,
}
#[derive(Serialize, Deserialize, Debug, PartialEq)]
enum Kind { Plain, Pair(u8, char), Named { a: bool }, One(Box<Point>) }
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type")]
enum Event { Click { x: i32 }, Key { code: String } }
#[derive(Serialize, Deserialize, Debug)]
#[serde(untagged)]
enum Any { N(i64), S(String), L(Vec<Any>) }
fn main() {
    let c = Config { user_name: "ann \"q\"\n".into(), retry_count: 3, nick: None, points: vec![Point { x: 1, y: -2 }], extra: [("pi".to_string(), 3.5)].into_iter().collect(), kind: Kind::Pair(7, 'é') };
    let s = serde_json::to_string(&c).unwrap();
    println!("{}", s);
    let back: Config = serde_json::from_str(&s).unwrap();
    println!("{:?} {}", back, back == c);
    println!("{}", serde_json::to_string_pretty(&vec![Kind::Plain, Kind::Named { a: true }, Kind::One(Box::new(Point { x: 0, y: 9 }))]).unwrap());
    let c: Config = serde_json::from_str(r#"{"userName":"b","nick":"bee","points":[],"extra":{"e":1e3},"kind":"Plain"}"#).unwrap();
    println!("{:?}", c);
    println!("{:?}", serde_json::from_str::<Point>(r#"{"x": 1}"#).unwrap_err().to_string());
    println!("{}", serde_json::from_str::<Point>("{\"x\": 1,\n \"y\": \"no\"}").unwrap_err());
    let e: Vec<Event> = serde_json::from_str(r#"[{"type":"Click","x":4},{"code":"Esc","type":"Key"}]"#).unwrap();
    println!("{:?} {}", e, serde_json::to_string(&e).unwrap());
    let a: Any = serde_json::from_str(r#"[1, "two", [3]]"#).unwrap();
    println!("{:?} {}", a, serde_json::to_string(&a).unwrap());
    let v: serde_json::Value = serde_json::from_str(r#"{"a": [1, 2.5, null, true], "b": {"c": "d"}}"#).unwrap();
    println!("{} {} {:?}", v["a"][1], v["b"]["c"], v.get("zz"));
    println!("{}", v);
    println!("{}", serde_json::json!({ "k": [1, 2, { "n": null }], "s": "t" }));
}
