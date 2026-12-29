//! The four enum representations supported by serde, plus variant attributes.
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::fmt::Debug;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
enum External {
    Ping,
    Echo(String),
    Move(i32, i32),
    Resize { width: u32, height: u32 },
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Internal {
    Heartbeat,
    UserJoined { id: u64, name: String },
    #[serde(rename = "msg", alias = "message")]
    ChatMessage(ChatBody),
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct ChatBody {
    from: String,
    text: String,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", content = "args", rename_all = "SCREAMING_SNAKE_CASE")]
enum Adjacent {
    NoOp,
    AddPair(f64, f64),
    SetName(String),
    #[serde(rename_all = "camelCase")]
    CopyRange { from_index: usize, to_index: usize },
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
enum Untagged {
    Null,
    Flag(bool),
    Int(i64),
    Float(f64),
    Text(String),
    List(Vec<Untagged>),
    Point { x: i32, y: i32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Level {
    Debug,
    Info,
    Warn,
    #[serde(other)]
    Unknown,
}

fn round_trip<T: Serialize + DeserializeOwned + Debug + PartialEq>(label: &str, values: Vec<T>) {
    println!("== {label}");
    for value in values {
        let json = serde_json::to_string(&value).unwrap();
        let back: T = serde_json::from_str(&json).unwrap();
        println!("{json:<60} same={}", back == value);
    }
}

fn show_error<T: DeserializeOwned + Debug>(json: &str) {
    match serde_json::from_str::<T>(json) {
        Ok(v) => println!("{json} => {v:?}"),
        Err(e) => println!("{json} => error: {e}"),
    }
}

fn main() {
    use External::*;
    round_trip("external", vec![Ping, Echo("hi".into()), Move(-1, 7), Resize { width: 80, height: 24 }]);
    let chat = ChatBody { from: "ann".into(), text: "hello".into() };
    round_trip("internal", vec![
        Internal::Heartbeat,
        Internal::UserJoined { id: 9, name: "bob".into() },
        Internal::ChatMessage(chat),
    ]);
    round_trip("adjacent", vec![
        Adjacent::NoOp,
        Adjacent::AddPair(1.5, 2.0),
        Adjacent::SetName("n".into()),
        Adjacent::CopyRange { from_index: 1, to_index: 5 },
    ]);
    round_trip("untagged", vec![
        Untagged::Null,
        Untagged::Flag(true),
        Untagged::List(vec![Untagged::Int(1), Untagged::Float(1.5), Untagged::Text("x".into())]),
        Untagged::Point { x: 1, y: 2 },
    ]);
    println!("== errors");
    show_error::<External>(r#""Pong""#);
    show_error::<External>(r#"{"Move":[1]}"#);
    show_error::<External>(r#"{"Resize":{"width":1}}"#);
    show_error::<Internal>(r#"{"id":1}"#);
    show_error::<Internal>(r#"{"type":"nope"}"#);
    show_error::<Internal>(r#"{"text":"late tag","from":"z","type":"message"}"#);
    show_error::<Adjacent>(r#"{"op":"ADD_PAIR"}"#);
    show_error::<Adjacent>(r#"{"args":"zed","op":"SET_NAME"}"#);
    show_error::<Untagged>(r#"{"x":1}"#);
    show_error::<Vec<Level>>(r#"["debug","warn","fatal","info"]"#);
}
