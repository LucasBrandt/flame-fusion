//! Flags inside packed protocol headers: external bits, TryFrom and error reporting.
use bitflags::{bitflags, Flags};
use std::error::Error;
use std::fmt;

bitflags! {
    /// TCP header flags; reserved bits are preserved.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    struct TcpFlags: u8 {
        const FIN = 0x01;
        const SYN = 0x02;
        const RST = 0x04;
        const PSH = 0x08;
        const ACK = 0x10;
        const URG = 0x20;
        const _ = !0;
    }

    /// Capabilities are signed on the wire.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct Caps: i16 {
        const COMPRESS = 1;
        const ENCRYPT = 1 << 4;
        const LEGACY = i16::MIN;
    }
}

#[derive(Debug, PartialEq)]
struct Segment<'a> {
    ports: (u16, u16),
    flags: TcpFlags,
    caps: Caps,
    payload: &'a [u8],
}

#[derive(Debug, PartialEq)]
enum HeaderError {
    Short(usize),
    UnknownCaps { bits: i16, known: Caps },
    Contradiction(TcpFlags),
}

impl fmt::Display for HeaderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HeaderError::Short(n) => write!(f, "segment of {n} bytes is too short"),
            HeaderError::UnknownCaps { bits, known } => {
                write!(f, "unknown capability bits {:#06x} besides {known:?}", bits & !known.bits())
            }
            HeaderError::Contradiction(flags) => write!(f, "flags {flags:?} exclude each other"),
        }
    }
}

impl Error for HeaderError {}

impl<'a> TryFrom<&'a [u8]> for Segment<'a> {
    type Error = HeaderError;

    fn try_from(data: &'a [u8]) -> Result<Self, HeaderError> {
        let [p0, p1, q0, q1, flags, c0, c1, payload @ ..] = data else {
            return Err(HeaderError::Short(data.len()));
        };
        let flags = TcpFlags::from_bits_retain(*flags);
        if flags.contains(TcpFlags::SYN) && flags.intersects(TcpFlags::FIN | TcpFlags::RST) {
            return Err(HeaderError::Contradiction(flags));
        }
        let bits = i16::from_be_bytes([*c0, *c1]);
        let caps = Caps::from_bits(bits)
            .ok_or_else(|| HeaderError::UnknownCaps { bits, known: Caps::from_bits_truncate(bits) })?;
        let ports = (u16::from_be_bytes([*p0, *p1]), u16::from_be_bytes([*q0, *q1]));
        Ok(Segment { ports, flags, caps, payload })
    }
}

impl Segment<'_> {
    fn encode(&self) -> Vec<u8> {
        let ports = [self.ports.0.to_be_bytes(), self.ports.1.to_be_bytes()].concat();
        [&ports[..], &[self.flags.bits()], &self.caps.bits().to_be_bytes(), self.payload].concat()
    }

    fn reply(&self) -> Option<TcpFlags> {
        match self.flags {
            TcpFlags::SYN => Some(TcpFlags::SYN | TcpFlags::ACK),
            f if f.contains(TcpFlags::FIN) => Some(TcpFlags::FIN | TcpFlags::ACK),
            f if f.intersects(TcpFlags::PSH | TcpFlags::URG) => Some(TcpFlags::ACK),
            _ => None,
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("all tcp: {:?} {:#x}, all caps: {:?} {}", TcpFlags::all(), TcpFlags::all().bits(), Caps::all(), Caps::all().bits());
    let packets: [&[u8]; 6] = [
        &[0, 80, 0x1f, 0x90, 0x02, 0, 0x11], &[0, 80, 0x1f, 0x90, 0x18, 0x80, 0x01, b'h', b'i'],
        &[1, 1, 2, 2, 0xc1, 0, 0], &[1, 2, 3], &[0, 1, 0, 2, 0x06, 0, 0], &[0, 1, 0, 2, 0x10, 0x01, 0x10],
    ];
    for data in packets {
        match Segment::try_from(data) {
            Ok(seg) => println!("{seg:?}\n  reply {:?} encodes back: {}", seg.reply(), seg.encode() == data),
            Err(e) => println!("{e}\n  {e:?}"),
        }
    }
    let odd = TcpFlags::from_bits_truncate(0xff) - TcpFlags::from_bits_retain(0x3f);
    println!("{odd:?} unknown={} {}", odd.contains_unknown_bits(), odd.iter().count());
    println!("{:?} {:?}", !Caps::LEGACY, Caps::from_bits_truncate(-1));
    let last = Segment::try_from(&[0u8, 9, 0, 9, 0, 0x7f, 0xff][..])?;
    println!("{last:?}");
    Ok(())
}
