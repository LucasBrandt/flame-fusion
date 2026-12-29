//# serde_urlencoded = "0.7"
//# serde = { version = "1", features = ["derive"] }
fn main() {
    let meal = vec![("bread".to_owned(), "baguette".to_owned()), ("cheese".to_owned(), "comté & co".to_owned())];
    let s = serde_urlencoded::to_string(&meal).unwrap();
    println!("{s}");
    println!("{:?}", serde_urlencoded::from_str::<Vec<(String, String)>>(&s));
    #[derive(serde::Serialize, serde::Deserialize, Debug)]
    struct Q { page: u32, q: Option<String>, on: bool }
    println!("{}", serde_urlencoded::to_string(Q { page: 2, q: None, on: true }).unwrap());
    println!("{:?}", serde_urlencoded::from_str::<Q>("page=3&q=a+b&on=false"));
    println!("{}", serde_urlencoded::from_str::<Q>("page=x&on=true").unwrap_err());
}
