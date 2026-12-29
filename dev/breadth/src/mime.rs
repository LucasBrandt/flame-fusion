//# mime = "0.3"
fn main() {
    let text = mime::TEXT_PLAIN_UTF_8;
    println!("{text} {} {:?}", text.type_(), text.get_param(mime::CHARSET));
    let m: mime::Mime = "multipart/form-data; boundary=ABCDEFG".parse().unwrap();
    println!("{:?} {:?}", m.get_param("boundary").unwrap().as_str(), m.essence_str());
    match (mime::IMAGE_SVG.type_(), mime::IMAGE_SVG.subtype(), mime::IMAGE_SVG.suffix()) {
        (mime::IMAGE, s, x) => println!("image {s} {x:?}"),
        _ => println!("other"),
    }
    println!("{}", "bad".parse::<mime::Mime>().unwrap_err());
}
