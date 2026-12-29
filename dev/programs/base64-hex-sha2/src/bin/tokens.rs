//! Signs little tokens with a hash and encodes them for a url.
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::{DecodeError, Engine};
use sha2::{Digest, Sha256, Sha512};
use std::fmt;

#[derive(Debug)]
enum TokenError {
    Shape,
    Encoding(DecodeError),
    Signature,
    Text(std::str::Utf8Error),
}
impl fmt::Display for TokenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenError::Shape => write!(f, "a token has two parts"),
            TokenError::Encoding(e) => write!(f, "bad base64: {e}"),
            TokenError::Signature => f.write_str("signature does not match"),
            TokenError::Text(e) => write!(f, "not text: {e}"),
        }
    }
}
impl From<DecodeError> for TokenError {
    fn from(e: DecodeError) -> Self {
        TokenError::Encoding(e)
    }
}

fn sign(key: &[u8], body: &[u8]) -> Vec<u8> {
    let mut h = Sha256::new();
    h.update(key);
    h.update([body.len() as u8]);
    h.update(body);
    h.finalize().to_vec()
}
fn issue(key: &[u8], body: &str) -> String {
    format!("{}.{}", URL_SAFE_NO_PAD.encode(body), URL_SAFE_NO_PAD.encode(sign(key, body.as_bytes())))
}
fn verify(key: &[u8], token: &str) -> Result<String, TokenError> {
    let (body, sig) = token.split_once('.').ok_or(TokenError::Shape)?;
    let body = URL_SAFE_NO_PAD.decode(body)?;
    if sign(key, &body) != URL_SAFE_NO_PAD.decode(sig)? {
        return Err(TokenError::Signature);
    }
    std::str::from_utf8(&body).map(str::to_owned).map_err(TokenError::Text)
}

fn main() {
    let token = issue(b"key", "user=7;role=admin");
    println!("{token}");
    println!("{:?}", verify(b"key", &token));
    for (key, t) in [("other", token.as_str()), ("key", "abc"), ("key", "a!b.c"), ("key", "YQ.YQ")] {
        println!("{}", verify(key.as_bytes(), t).unwrap_err());
    }
    println!("{}", hex::encode(Sha256::digest(b"hello world")));
    println!("{:x}", Sha512::digest(b""));
    println!("{} {:?}", STANDARD.encode([0xfbu8, 0xff, 0]), STANDARD.decode("+/8A"));
    println!("{:?} {}", hex::decode("c0ffee"), hex::decode("xyz").unwrap_err());
    let mut four = [0u8; 4];
    println!("{:?} {four:?}", hex::decode_to_slice("01020304", &mut four));
}
