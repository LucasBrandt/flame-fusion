//# toml_datetime = "1"
use toml_datetime::{Date, Datetime, Offset, Time};
fn main() {
    let d: Datetime = "1979-05-27T07:32:00.5-08:00".parse().unwrap();
    println!("{d} {:?}", d.offset);
    println!("{:?}", "1979-05-27".parse::<Datetime>());
    println!("{}", "1979-13-27".parse::<Datetime>().unwrap_err());
    let t = Datetime { date: Some(Date { year: 2000, month: 1, day: 2 }), time: None::<Time>, offset: None };
    println!("{t} {}", Offset::Z);
}
