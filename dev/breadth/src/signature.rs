//# signature = "3"
use signature::{Error, Keypair, Signer, Verifier};
struct Key(u8);
#[derive(Clone, Debug, PartialEq)]
struct Sig(u8);
impl Signer<Sig> for Key {
    fn try_sign(&self, m: &[u8]) -> Result<Sig, Error> { if m.is_empty() { Err(Error::new()) } else { Ok(Sig(m.iter().fold(self.0, |a, b| a ^ b))) } }
}
impl Verifier<Sig> for Key {
    fn verify(&self, m: &[u8], s: &Sig) -> Result<(), Error> { if self.try_sign(m)? == *s { Ok(()) } else { Err(Error::new()) } }
}
#[derive(Clone)] struct Pub;
impl Keypair for Key { type VerifyingKey = Pub; fn verifying_key(&self) -> Pub { Pub } }
fn main() {
    let k = Key(9);
    let s = k.sign(b"msg");
    println!("{s:?} {:?} {}", k.verify(b"msg", &s), k.verify(b"other", &s).unwrap_err());
    println!("{:?}", k.try_sign(b"").is_err());
}
