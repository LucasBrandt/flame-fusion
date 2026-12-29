//# httpdate = "1"
use httpdate::{fmt_http_date, parse_http_date, HttpDate};
use std::time::{Duration, UNIX_EPOCH};
fn main() {
    let t = UNIX_EPOCH + Duration::from_secs(1475419451);
    println!("{}", fmt_http_date(t));
    println!("{}", parse_http_date("Sun, 02 Oct 2016 14:44:11 GMT").unwrap() == t);
    println!("{:?}", parse_http_date("Sunday, 02-Oct-16 14:44:11 GMT").unwrap().duration_since(UNIX_EPOCH));
    println!("{} {}", HttpDate::from(t), "x".parse::<HttpDate>().unwrap_err());
}
