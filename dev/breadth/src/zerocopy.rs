//# zerocopy = { version = "0.8", features = ["derive"] }
use zerocopy::{big_endian::U16, FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};
#[derive(FromBytes, IntoBytes, Immutable, KnownLayout, Unaligned, Debug)]
#[repr(C)]
struct UdpHeader {
    src_port: U16,
    dst_port: U16,
    length: U16,
    checksum: [u8; 2],
}
fn main() {
    let bytes = [0u8, 80, 1, 187, 0, 12, 0xab, 0xcd, 1, 2, 3, 4];
    let (header, body) = UdpHeader::ref_from_prefix(&bytes).unwrap();
    println!("{} {} {:x?} {:?}", header.src_port.get(), header.dst_port, header.checksum, body);
    println!("{}", UdpHeader::read_from_bytes(&bytes[..]).is_err());
    let h = UdpHeader { src_port: U16::new(5), dst_port: 6.into(), length: U16::ZERO, checksum: [1, 2] };
    println!("{:?}", h.as_bytes());
    println!("{:?}", u32::read_from_bytes(&[1, 0, 0, 0][..]).unwrap());
}
