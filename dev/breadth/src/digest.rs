//# digest = "0.11"
//# sha2 = "0.11"
use digest::{Digest, DynDigest, Update};
use sha2::{Sha256, Sha512};
fn hash_all<D: Digest>(parts: &[&str]) -> Vec<u8> {
    let mut h = D::new();
    for p in parts {
        Digest::update(&mut h, p);
    }
    h.finalize().to_vec()
}
fn dynamic(h: &mut dyn DynDigest, data: &[u8]) -> Box<[u8]> {
    h.update(data);
    h.finalize_reset()
}
fn main() {
    println!("{:02x?}", hash_all::<Sha256>(&["hello ", "world"]));
    println!("{}", <Sha512 as Digest>::output_size());
    let mut h = Sha256::new();
    println!("{:02x?}", dynamic(&mut h, b"abc"));
    let h = digest::Update::chain(Sha256::new(), b"x");
    println!("{:02x?}", &Digest::finalize(h)[..4]);
}
