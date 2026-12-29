//! Takes links apart, resolves relative ones and cleans up queries.
use percent_encoding::{percent_decode_str, utf8_percent_encode, NON_ALPHANUMERIC};
use std::collections::BTreeSet;
use url::{Host, Url};

fn describe(url: &Url) -> String {
    let host = match url.host() {
        Some(Host::Domain(d)) => format!("domain {d}"),
        Some(Host::Ipv4(ip)) => format!("ip {ip}"),
        Some(Host::Ipv6(ip)) => format!("ip6 {ip}"),
        None => "no host".into(),
    };
    format!("{} | {host} | {:?} | {}", url.scheme(), url.port_or_known_default(), url.path())
}

fn main() -> Result<(), url::ParseError> {
    let base = Url::parse("https://example.com/docs/guide/index.html?x=1#top")?;
    for link in ["intro.html", "../api/", "/about", "//cdn.example.com/a.js", "?page=2", "#end", "mailto:me@example.com", "http://127.0.0.1:8080/x y"] {
        let url = base.join(link)?;
        println!("{link:<28} {url}\n    {}", describe(&url));
    }
    let mut url = Url::parse("http://user:secret@Example.COM:80/search?q=rust+lang&utm_source=x&page=3&q=caf%C3%A9")?;
    println!("{} {} {:?} {:?}", url, url.username(), url.password(), url.port());
    let keep: Vec<(String, String)> = url.query_pairs().filter(|(k, _)| !k.starts_with("utm_")).map(|(k, v)| (k.into_owned(), v.into_owned())).collect();
    println!("{keep:?}");
    url.query_pairs_mut().clear().extend_pairs(&keep).append_pair("lang", "nb & nn");
    url.set_password(None).unwrap();
    url.set_fragment(Some("results"));
    println!("{url}");
    println!("{:?}", url.path_segments().map(|s| s.collect::<Vec<_>>()));
    for bad in ["example.com", "http://", "http://a b/", "http://[::1", "https://example.com:99999/"] {
        println!("{bad:?}: {}", Url::parse(bad).unwrap_err());
    }
    let encoded = utf8_percent_encode("50% off/ø", NON_ALPHANUMERIC).to_string();
    println!("{encoded} {}", percent_decode_str(&encoded).decode_utf8_lossy());
    let set: BTreeSet<Url> = ["http://b.com", "http://a.com", "http://b.com/"].iter().filter_map(|s| s.parse().ok()).collect();
    println!("{:?}", set.iter().map(Url::as_str).collect::<Vec<_>>());
    Ok(())
}
