//# prost-types = "0.14"
//# prost = "0.14"
use prost_types::{Duration, Timestamp, Value, value::Kind};
use prost::Message;
fn main() {
    let t = Timestamp::date_time(2024, 2, 29, 1, 2, 3).unwrap();
    println!("{t} {:?}", "1970-01-01T00:00:05Z".parse::<Timestamp>());
    println!("{} {:?}", Duration { seconds: 1, nanos: 500_000_000 }, std::time::Duration::try_from(Duration { seconds: 2, nanos: 3 }));
    let v = Value { kind: Some(Kind::StringValue("x".into())) };
    println!("{:?} {:?}", v.encode_to_vec(), Value::decode(&v.encode_to_vec()[..]).unwrap() == v);
}
