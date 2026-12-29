//! ron::Value, Options with extensions, and spanned errors with a snippet.
use ron::extensions::Extensions;
use ron::{Map, Number, Options, Value};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Window {
    title: String,
    size: (u16, u16),
    mode: Mode,
    opacity: Option<f32>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
enum Mode {
    Windowed,
    Fullscreen { monitor: u8 },
}

fn show(value: &Value, depth: usize) {
    let pad = " ".repeat(depth * 2);
    match value {
        Value::Map(map) => {
            println!("{pad}map of {}", map.len());
            for (k, v) in map.iter() {
                println!("{pad}- {k:?}");
                show(v, depth + 1);
            }
        }
        Value::Seq(items) => {
            println!("{pad}seq of {}", items.len());
            items.iter().for_each(|v| show(v, depth + 1));
        }
        Value::Option(inner) => match inner {
            Some(v) => show(v, depth + 1),
            None => println!("{pad}none"),
        },
        Value::Number(n) => println!("{pad}number {}", n.into_f64()),
        other => println!("{pad}{other:?}"),
    }
}

fn main() {
    let value: Value =
        ron::from_str(r#"{"list": [1, -2, 3.5, 'c'], 7: Some("seven"), "none": None, "unit": (), "t": true}"#)
            .unwrap();
    show(&value, 0);
    println!("{}", ron::to_string(&value).unwrap());

    let mut map = Map::new();
    map.insert(Value::String("width".into()), Value::Number(Number::from(640u16)));
    map.insert(Value::String("height".into()), Value::Number(Number::from(480u16)));
    println!("{}", ron::to_string(&Value::Map(map)).unwrap());
    println!("{:?}", Value::Seq(vec![Value::Bool(true), Value::Bool(false)]).into_rust::<Vec<bool>>());

    let options = Options::default()
        .with_default_extension(Extensions::IMPLICIT_SOME)
        .with_default_extension(Extensions::UNWRAP_NEWTYPES);
    let text = r#"(title: "main", size: (80, 24), mode: Fullscreen(monitor: 1), opacity: 0.5)"#;
    println!("{:?}", options.from_str::<Window>(text));
    println!("{:?}", ron::from_str::<Window>(text).map_err(|e| e.to_string()));

    let samples = [
        r#"(title: "a", size: (1, 2), mode: Windowed, opacity: None)"#,
        r#"(title: "a", size: (1, 2), mode: Windowed)"#,
        r#"(title: "a", size: (1, 2), mode: Tiled, opacity: None)"#,
        r#"(title: "a", size: (1, 70000), mode: Windowed, opacity: None)"#,
        r#"(title: "a", size: (1), mode: Windowed, opacity: None)"#,
        r#"(title: "a", colour: 3)"#,
        r#"(title: "a", title: "b")"#,
        r#"(title: a)"#,
        "(\n  title: \"open,\n  size: (1, 2)\n)",
        "(title: \"a\"\n size: (1, 2))",
        r#"Door(title: "a")"#,
        r#"(title: "a", size: (1, 2), mode: Windowed, opacity: None) x"#,
        "",
        "(title: \"\\z\")",
        "/* never closed",
    ];
    let mut failed = Vec::new();
    for (index, source) in samples.iter().enumerate() {
        match ron::from_str::<Window>(source) {
            Ok(w) => println!("#{index}: {w:?}"),
            Err(e) => {
                println!("#{index}: {}:{}: {} [{:?}]", e.span.start.line, e.span.start.col, e.code, e.code);
                failed.push(e);
            }
        }
    }
    println!("{} of {} failed", failed.len(), samples.len());
    let last = failed.pop().unwrap();
    Err::<(), _>(last).unwrap();
}
