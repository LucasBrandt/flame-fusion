//# idna = "1"
fn main() {
    println!("{:?}", idna::domain_to_ascii("bücher.example"));
    println!("{:?}", idna::domain_to_ascii("Faß.de"));
    println!("{:?}", idna::domain_to_unicode("xn--bcher-kva.example"));
    println!("{:?}", idna::domain_to_ascii("日本語.jp"));
    println!("{}", idna::domain_to_ascii_strict("a_b.com").is_err());
    println!("{:?} {:?}", idna::punycode::encode_str("ü"), idna::punycode::decode_to_string("tda"));
}
