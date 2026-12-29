//# miniz_oxide = "0.9"
use miniz_oxide::deflate::{compress_to_vec, compress_to_vec_zlib};
use miniz_oxide::inflate::{decompress_to_vec, decompress_to_vec_zlib};
fn main() {
    let data = b"hello hello hello hello world, hello hello".to_vec();
    let compressed = compress_to_vec(&data, 6);
    println!("{} {:02x?}", compressed.len(), compressed);
    println!("{}", decompress_to_vec(&compressed).unwrap() == data);
    let z = compress_to_vec_zlib(&data, 9);
    println!("{:02x?} {}", &z[..2], decompress_to_vec_zlib(&z).unwrap() == data);
    println!("{}", decompress_to_vec(&[9, 9, 9]).unwrap_err());
}
