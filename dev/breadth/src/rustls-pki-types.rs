//# rustls-pki-types = "1"
use rustls_pki_types::{pem::PemObject, CertificateDer, PrivateKeyDer, ServerName, UnixTime};
fn main() {
    let pem = b"junk\n-----BEGIN CERTIFICATE-----\nMAMCAQU=\n-----END CERTIFICATE-----\n-----BEGIN PRIVATE KEY-----\nAAEC\n-----END PRIVATE KEY-----\n";
    println!("{:?}", CertificateDer::pem_slice_iter(pem).map(|c| c.unwrap().to_vec()).collect::<Vec<_>>());
    println!("{:?}", PrivateKeyDer::from_pem_slice(pem).unwrap().secret_der());
    println!("{:?} {:?}", ServerName::try_from("example.com"), ServerName::try_from("10.0.0.1"));
    println!("{} {}", ServerName::try_from("a b").unwrap_err(), UnixTime::since_unix_epoch(std::time::Duration::from_secs(5)).as_secs());
}
