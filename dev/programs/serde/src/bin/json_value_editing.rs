//! Working with untyped JSON: json!, Value, Map, pointer, merging and indexing.
use serde_json::{json, map::Entry, Map, Value};

fn merge(target: &mut Value, patch: &Value) {
    match (target, patch) {
        (Value::Object(t), Value::Object(p)) => {
            for (k, v) in p {
                if v.is_null() {
                    t.remove(k);
                } else {
                    merge(t.entry(k.clone()).or_insert(Value::Null), v);
                }
            }
        }
        (t, p) => *t = p.clone(),
    }
}

fn walk(path: &mut Vec<String>, value: &Value, out: &mut Vec<String>) {
    match value {
        Value::Object(m) if !m.is_empty() => {
            for (k, v) in m {
                path.push(k.replace('~', "~0").replace('/', "~1"));
                walk(path, v, out);
                path.pop();
            }
        }
        Value::Array(a) if !a.is_empty() => {
            for (i, v) in a.iter().enumerate() {
                path.push(i.to_string());
                walk(path, v, out);
                path.pop();
            }
        }
        leaf => out.push(format!("/{} = {leaf}", path.join("/"))),
    }
}

fn type_name(v: &Value) -> &'static str {
    match v {
        Value::Null => "null",
        Value::Bool(_) => "bool",
        Value::Number(n) if n.is_f64() => "float",
        Value::Number(_) => "integer",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn main() {
    let version = 3;
    let features = vec!["derive", "std"];
    let mut doc = json!({
        "name": "widget",
        "version": version,
        "features": features,
        "size": { "w": 10, "h": 2.5, "unit": null },
        "a/b": { "m~n": [true, false, null] },
        format!("dyn-{}", version): (1, "two", 3.0),
        "empty": [], "nested": [{ "id": 1 }, { "id": 2 }],
    });
    println!("{doc}");
    println!("{doc:#}");

    println!("name={:?} missing={:?}", doc["name"].as_str(), doc["nope"]["deeper"][3]);
    println!("h={:?} as_i64={:?}", doc["size"]["h"].as_f64(), doc["size"]["h"].as_i64());
    println!("ptr={:?}", doc.pointer("/a~1b/m~0n/1"));
    println!("ptr={:?} {:?}", doc.pointer("/nested/1/id"), doc.pointer("/nested/01/id"));
    if let Some(v) = doc.pointer_mut("/nested/0/id") {
        *v = json!("replaced");
    }
    let taken = doc["features"].take();
    println!("taken={taken} left={}", doc["features"]);
    doc["size"]["depth"] = 7.into();
    doc["nested"].as_array_mut().unwrap().push(Value::from(vec![1u8, 2]));

    merge(&mut doc, &json!({"size": {"unit": "cm", "w": null}, "empty": {"now": "object"}, "name": null}));
    let mut lines = Vec::new();
    walk(&mut Vec::new(), &doc, &mut lines);
    println!("{}", lines.join("\n"));

    let map: &mut Map<String, Value> = doc.as_object_mut().unwrap();
    match map.entry("version") {
        Entry::Occupied(mut e) => {
            let old = e.insert(json!(4));
            println!("version {old} -> {}", e.get());
        }
        Entry::Vacant(_) => unreachable!(),
    }
    map.entry("counter").and_modify(|v| *v = json!(1)).or_insert_with(|| json!(0));
    map.retain(|k, _| !k.starts_with("dyn"));
    println!("keys: {:?}", map.keys().collect::<Vec<_>>());
    for (k, v) in map.iter() {
        println!("{k:>8}: {}", type_name(v));
    }
    println!("{:?}", doc["size"]);
    println!("{}", json!(1) == 1 && json!("a") == "a" && json!(true) == true && json!(1) != json!(1.0));
    let collected: Value = [("x", 1), ("y", 2)].into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    println!("{collected} {}", Value::from_iter(["p", "q"]));

    // Mutable indexing into something that is not an object panics.
    let mut number = json!(10);
    number["key"] = json!("value");
}
