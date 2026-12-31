use std::cmp::Ordering;
use std::error::Error;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::io::{self, check, close, plain_error, ErrorKind, Handle, Read, Write};
use std::ops::{Add, BitAnd, BitAndAssign, BitOr, BitOrAssign, Not, Sub};
use std::str::FromStr;
use std::time::Duration;

// ---- IP addresses ----

#[derive(Copy, Clone, Eq, PartialEq, Hash, PartialOrd, Ord)]
pub enum IpAddr {
    V4(Ipv4Addr),
    V6(Ipv6Addr),
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ipv4Addr {
    bits: u32,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ipv6Addr {
    bits: u128,
}

impl Hash for Ipv4Addr {
    fn hash<H: Hasher>(&self, state: &mut H) {
        u32::from_le_bytes(self.octets()).hash(state)
    }
}

impl Hash for Ipv6Addr {
    fn hash<H: Hasher>(&self, state: &mut H) {
        u128::from_le_bytes(self.octets()).hash(state)
    }
}

impl IpAddr {
    pub const fn is_unspecified(&self) -> bool {
        match self {
            IpAddr::V4(ip) => ip.is_unspecified(),
            IpAddr::V6(ip) => ip.is_unspecified(),
        }
    }

    pub const fn is_loopback(&self) -> bool {
        match self {
            IpAddr::V4(ip) => ip.is_loopback(),
            IpAddr::V6(ip) => ip.is_loopback(),
        }
    }

    pub const fn is_multicast(&self) -> bool {
        match self {
            IpAddr::V4(ip) => ip.is_multicast(),
            IpAddr::V6(ip) => ip.is_multicast(),
        }
    }

    pub const fn is_ipv4(&self) -> bool {
        matches!(self, IpAddr::V4(_))
    }

    pub const fn is_ipv6(&self) -> bool {
        matches!(self, IpAddr::V6(_))
    }

    pub const fn to_canonical(&self) -> IpAddr {
        match self {
            IpAddr::V4(_) => *self,
            IpAddr::V6(ip) => ip.to_canonical(),
        }
    }
}

impl Ipv4Addr {
    pub const BITS: u32 = 32;
    pub const LOCALHOST: Ipv4Addr = Ipv4Addr { bits: 0x7f00_0001 };
    pub const UNSPECIFIED: Ipv4Addr = Ipv4Addr { bits: 0 };
    pub const BROADCAST: Ipv4Addr = Ipv4Addr { bits: 0xffff_ffff };

    pub const fn new(a: u8, b: u8, c: u8, d: u8) -> Ipv4Addr {
        Ipv4Addr { bits: (a as u32) << 24 | (b as u32) << 16 | (c as u32) << 8 | d as u32 }
    }

    pub const fn to_bits(self) -> u32 {
        self.bits
    }

    pub const fn from_bits(bits: u32) -> Ipv4Addr {
        Ipv4Addr { bits }
    }

    pub const fn octets(&self) -> [u8; 4] {
        self.bits.to_be_bytes()
    }

    pub const fn from_octets(octets: [u8; 4]) -> Ipv4Addr {
        Ipv4Addr { bits: u32::from_be_bytes(octets) }
    }

    pub const fn is_unspecified(&self) -> bool {
        self.bits == 0
    }

    pub const fn is_loopback(&self) -> bool {
        self.bits >> 24 == 127
    }

    pub const fn is_private(&self) -> bool {
        self.bits >> 24 == 10 || self.bits >> 20 == 0xac1 || self.bits >> 16 == 0xc0a8
    }

    pub const fn is_link_local(&self) -> bool {
        self.bits >> 16 == 0xa9fe
    }

    pub const fn is_multicast(&self) -> bool {
        self.bits >> 28 == 14
    }

    pub const fn is_broadcast(&self) -> bool {
        self.bits == 0xffff_ffff
    }

    pub const fn is_documentation(&self) -> bool {
        let net = self.bits >> 8;
        net == 0xc00002 || net == 0xc63364 || net == 0xcb0071
    }

    pub const fn to_ipv6_compatible(&self) -> Ipv6Addr {
        Ipv6Addr { bits: self.bits as u128 }
    }

    pub const fn to_ipv6_mapped(&self) -> Ipv6Addr {
        Ipv6Addr { bits: 0xffff << 32 | self.bits as u128 }
    }
}

impl Ipv6Addr {
    pub const BITS: u32 = 128;
    pub const LOCALHOST: Ipv6Addr = Ipv6Addr { bits: 1 };
    pub const UNSPECIFIED: Ipv6Addr = Ipv6Addr { bits: 0 };

    pub const fn new(a: u16, b: u16, c: u16, d: u16, e: u16, f: u16, g: u16, h: u16) -> Ipv6Addr {
        Ipv6Addr::from_segments([a, b, c, d, e, f, g, h])
    }

    pub const fn to_bits(self) -> u128 {
        self.bits
    }

    pub const fn from_bits(bits: u128) -> Ipv6Addr {
        Ipv6Addr { bits }
    }

    pub const fn segments(&self) -> [u16; 8] {
        let mut out = [0; 8];
        for i in 0..8 {
            out[i] = (self.bits >> (112 - 16 * i)) as u16;
        }
        out
    }

    pub const fn from_segments(segments: [u16; 8]) -> Ipv6Addr {
        let mut bits = 0;
        for s in segments {
            bits = bits << 16 | s as u128;
        }
        Ipv6Addr { bits }
    }

    pub const fn octets(&self) -> [u8; 16] {
        self.bits.to_be_bytes()
    }

    pub const fn from_octets(octets: [u8; 16]) -> Ipv6Addr {
        Ipv6Addr { bits: u128::from_be_bytes(octets) }
    }

    pub const fn is_unspecified(&self) -> bool {
        self.bits == 0
    }

    pub const fn is_loopback(&self) -> bool {
        self.bits == 1
    }

    pub const fn is_unique_local(&self) -> bool {
        self.bits >> 121 == 0x7e
    }

    pub const fn is_unicast_link_local(&self) -> bool {
        self.bits >> 118 == 0x3fa
    }

    pub const fn is_multicast(&self) -> bool {
        self.bits >> 120 == 0xff
    }

    pub const fn to_ipv4_mapped(&self) -> Option<Ipv4Addr> {
        if self.bits >> 32 == 0xffff { Some(Ipv4Addr { bits: self.bits as u32 }) } else { None }
    }

    pub const fn to_ipv4(&self) -> Option<Ipv4Addr> {
        if self.bits >> 32 == 0xffff || self.bits >> 32 == 0 { Some(Ipv4Addr { bits: self.bits as u32 }) } else { None }
    }

    pub const fn to_canonical(&self) -> IpAddr {
        match self.to_ipv4_mapped() {
            Some(ip) => IpAddr::V4(ip),
            None => IpAddr::V6(*self),
        }
    }
}

impl fmt::Display for IpAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IpAddr::V4(ip) => fmt::Display::fmt(ip, f),
            IpAddr::V6(ip) => fmt::Display::fmt(ip, f),
        }
    }
}

impl fmt::Display for Ipv4Addr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [a, b, c, d] = self.octets();
        f.pad_as_whole(&format!("{}.{}.{}.{}", a, b, c, d))
    }
}

fn hex_groups(groups: &[u16]) -> String {
    groups.iter().map(|g| format!("{:x}", g)).collect::<Vec<String>>().join(":")
}

impl fmt::Display for Ipv6Addr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(ip) = self.to_ipv4_mapped() {
            return f.pad_as_whole(&format!("::ffff:{}", ip));
        }
        let segments = self.segments();
        let (mut start, mut len) = (0, 0);
        let mut run = 0;
        for i in 0..8 {
            run = if segments[i] == 0 { run + 1 } else { 0 };
            if run > len {
                len = run;
                start = i + 1 - run;
            }
        }
        if len > 1 {
            f.pad_as_whole(&format!("{}::{}", hex_groups(&segments[..start]), hex_groups(&segments[start + len..])))
        } else {
            f.pad_as_whole(&hex_groups(&segments))
        }
    }
}

impl fmt::Debug for IpAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Debug for Ipv4Addr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Debug for Ipv6Addr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Debug for SocketAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Debug for SocketAddrV4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Debug for SocketAddrV6 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl From<Ipv4Addr> for IpAddr {
    fn from(x: Ipv4Addr) -> IpAddr {
        IpAddr::V4(x)
    }
}

impl From<Ipv6Addr> for IpAddr {
    fn from(x: Ipv6Addr) -> IpAddr {
        IpAddr::V6(x)
    }
}

impl From<Ipv4Addr> for u32 {
    fn from(x: Ipv4Addr) -> u32 {
        x.bits
    }
}

impl From<u32> for Ipv4Addr {
    fn from(x: u32) -> Ipv4Addr {
        Ipv4Addr { bits: x }
    }
}

impl From<Ipv6Addr> for u128 {
    fn from(x: Ipv6Addr) -> u128 {
        x.bits
    }
}

impl From<u128> for Ipv6Addr {
    fn from(x: u128) -> Ipv6Addr {
        Ipv6Addr { bits: x }
    }
}

impl From<[u8; 4]> for Ipv4Addr {
    fn from(x: [u8; 4]) -> Ipv4Addr {
        Ipv4Addr::from_octets(x)
    }
}

impl From<[u8; 4]> for IpAddr {
    fn from(x: [u8; 4]) -> IpAddr {
        IpAddr::V4(Ipv4Addr::from_octets(x))
    }
}

impl From<[u8; 16]> for Ipv6Addr {
    fn from(x: [u8; 16]) -> Ipv6Addr {
        Ipv6Addr::from_octets(x)
    }
}

impl From<[u16; 8]> for Ipv6Addr {
    fn from(x: [u16; 8]) -> Ipv6Addr {
        Ipv6Addr::from_segments(x)
    }
}

impl From<[u8; 16]> for IpAddr {
    fn from(x: [u8; 16]) -> IpAddr {
        IpAddr::V6(Ipv6Addr::from_octets(x))
    }
}

impl From<[u16; 8]> for IpAddr {
    fn from(x: [u16; 8]) -> IpAddr {
        IpAddr::V6(Ipv6Addr::from_segments(x))
    }
}

impl PartialOrd<Ipv4Addr> for IpAddr {
    fn partial_cmp(&self, other: &Ipv4Addr) -> Option<Ordering> {
        match self {
            IpAddr::V4(ip) => ip.partial_cmp(other),
            IpAddr::V6(_) => Some(Ordering::Greater),
        }
    }
}

impl PartialOrd<IpAddr> for Ipv4Addr {
    fn partial_cmp(&self, other: &IpAddr) -> Option<Ordering> {
        match other {
            IpAddr::V4(ip) => self.partial_cmp(ip),
            IpAddr::V6(_) => Some(Ordering::Less),
        }
    }
}

impl PartialOrd<Ipv6Addr> for IpAddr {
    fn partial_cmp(&self, other: &Ipv6Addr) -> Option<Ordering> {
        match self {
            IpAddr::V4(_) => Some(Ordering::Less),
            IpAddr::V6(ip) => ip.partial_cmp(other),
        }
    }
}

impl PartialOrd<IpAddr> for Ipv6Addr {
    fn partial_cmp(&self, other: &IpAddr) -> Option<Ordering> {
        match other {
            IpAddr::V4(_) => Some(Ordering::Greater),
            IpAddr::V6(ip) => self.partial_cmp(ip),
        }
    }
}

impl PartialEq<Ipv4Addr> for IpAddr {
    fn eq(&self, other: &Ipv4Addr) -> bool {
        match self {
            IpAddr::V4(ip) => ip == other,
            _ => false,
        }
    }
}

impl PartialEq<IpAddr> for Ipv4Addr {
    fn eq(&self, other: &IpAddr) -> bool {
        match other {
            IpAddr::V4(ip) => ip == self,
            _ => false,
        }
    }
}

impl PartialEq<Ipv6Addr> for IpAddr {
    fn eq(&self, other: &Ipv6Addr) -> bool {
        match self {
            IpAddr::V6(ip) => ip == other,
            _ => false,
        }
    }
}

impl PartialEq<IpAddr> for Ipv6Addr {
    fn eq(&self, other: &IpAddr) -> bool {
        match other {
            IpAddr::V6(ip) => ip == self,
            _ => false,
        }
    }
}

impl Not for Ipv4Addr {
    type Output = Ipv4Addr;
    fn not(self) -> Ipv4Addr {
        Ipv4Addr { bits: !self.bits }
    }
}

impl BitAnd for Ipv4Addr {
    type Output = Ipv4Addr;
    fn bitand(self, rhs: Ipv4Addr) -> Ipv4Addr {
        Ipv4Addr { bits: self.bits & rhs.bits }
    }
}

impl BitAndAssign for Ipv4Addr {
    fn bitand_assign(&mut self, rhs: Ipv4Addr) {
        *self = *self & rhs;
    }
}

impl BitOr for Ipv4Addr {
    type Output = Ipv4Addr;
    fn bitor(self, rhs: Ipv4Addr) -> Ipv4Addr {
        Ipv4Addr { bits: self.bits | rhs.bits }
    }
}

impl BitOrAssign for Ipv4Addr {
    fn bitor_assign(&mut self, rhs: Ipv4Addr) {
        *self = *self | rhs;
    }
}

impl Not for Ipv6Addr {
    type Output = Ipv6Addr;
    fn not(self) -> Ipv6Addr {
        Ipv6Addr { bits: !self.bits }
    }
}

impl BitAnd for Ipv6Addr {
    type Output = Ipv6Addr;
    fn bitand(self, rhs: Ipv6Addr) -> Ipv6Addr {
        Ipv6Addr { bits: self.bits & rhs.bits }
    }
}

impl BitAndAssign for Ipv6Addr {
    fn bitand_assign(&mut self, rhs: Ipv6Addr) {
        *self = *self & rhs;
    }
}

impl BitOr for Ipv6Addr {
    type Output = Ipv6Addr;
    fn bitor(self, rhs: Ipv6Addr) -> Ipv6Addr {
        Ipv6Addr { bits: self.bits | rhs.bits }
    }
}

impl BitOrAssign for Ipv6Addr {
    fn bitor_assign(&mut self, rhs: Ipv6Addr) {
        *self = *self | rhs;
    }
}

// ---- socket addresses ----

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SocketAddr {
    V4(SocketAddrV4),
    V6(SocketAddrV6),
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct SocketAddrV4 {
    ip: Ipv4Addr,
    port: u16,
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct SocketAddrV6 {
    ip: Ipv6Addr,
    port: u16,
    flowinfo: u32,
    scope_id: u32,
}

impl SocketAddr {
    pub const fn new(ip: IpAddr, port: u16) -> SocketAddr {
        match ip {
            IpAddr::V4(a) => SocketAddr::V4(SocketAddrV4::new(a, port)),
            IpAddr::V6(a) => SocketAddr::V6(SocketAddrV6::new(a, port, 0, 0)),
        }
    }

    pub const fn ip(&self) -> IpAddr {
        match self {
            SocketAddr::V4(a) => IpAddr::V4(a.ip),
            SocketAddr::V6(a) => IpAddr::V6(a.ip),
        }
    }

    pub fn set_ip(&mut self, new_ip: IpAddr) {
        *self = SocketAddr::new(new_ip, self.port());
    }

    pub const fn port(&self) -> u16 {
        match self {
            SocketAddr::V4(a) => a.port,
            SocketAddr::V6(a) => a.port,
        }
    }

    pub fn set_port(&mut self, new_port: u16) {
        match self {
            SocketAddr::V4(a) => a.set_port(new_port),
            SocketAddr::V6(a) => a.set_port(new_port),
        }
    }

    pub const fn is_ipv4(&self) -> bool {
        matches!(self, SocketAddr::V4(_))
    }

    pub const fn is_ipv6(&self) -> bool {
        matches!(self, SocketAddr::V6(_))
    }
}

impl SocketAddrV4 {
    pub const fn new(ip: Ipv4Addr, port: u16) -> SocketAddrV4 {
        SocketAddrV4 { ip, port }
    }

    pub const fn ip(&self) -> &Ipv4Addr {
        &self.ip
    }

    pub fn set_ip(&mut self, new_ip: Ipv4Addr) {
        self.ip = new_ip;
    }

    pub const fn port(&self) -> u16 {
        self.port
    }

    pub fn set_port(&mut self, new_port: u16) {
        self.port = new_port;
    }
}

impl SocketAddrV6 {
    pub const fn new(ip: Ipv6Addr, port: u16, flowinfo: u32, scope_id: u32) -> SocketAddrV6 {
        SocketAddrV6 { ip, port, flowinfo, scope_id }
    }

    pub const fn ip(&self) -> &Ipv6Addr {
        &self.ip
    }

    pub fn set_ip(&mut self, new_ip: Ipv6Addr) {
        self.ip = new_ip;
    }

    pub const fn port(&self) -> u16 {
        self.port
    }

    pub fn set_port(&mut self, new_port: u16) {
        self.port = new_port;
    }

    pub const fn flowinfo(&self) -> u32 {
        self.flowinfo
    }

    pub fn set_flowinfo(&mut self, new_flowinfo: u32) {
        self.flowinfo = new_flowinfo;
    }

    pub const fn scope_id(&self) -> u32 {
        self.scope_id
    }

    pub fn set_scope_id(&mut self, new_scope_id: u32) {
        self.scope_id = new_scope_id;
    }
}

impl fmt::Display for SocketAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SocketAddr::V4(a) => fmt::Display::fmt(a, f),
            SocketAddr::V6(a) => fmt::Display::fmt(a, f),
        }
    }
}

impl fmt::Display for SocketAddrV4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad_as_whole(&format!("{}:{}", self.ip, self.port))
    }
}

impl fmt::Display for SocketAddrV6 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.scope_id == 0 {
            f.pad_as_whole(&format!("[{}]:{}", self.ip, self.port))
        } else {
            f.pad_as_whole(&format!("[{}%{}]:{}", self.ip, self.scope_id, self.port))
        }
    }
}

// Pads when there is a width or a precision, and only then.
trait PadWhole {
    fn pad_as_whole(&mut self, s: &str) -> fmt::Result;
}

impl PadWhole for fmt::Formatter<'_> {
    fn pad_as_whole(&mut self, s: &str) -> fmt::Result {
        if self.width().is_none() && self.precision().is_none() { self.write_str(s) } else { self.pad(s) }
    }
}

impl From<SocketAddrV4> for SocketAddr {
    fn from(a: SocketAddrV4) -> SocketAddr {
        SocketAddr::V4(a)
    }
}

impl From<SocketAddrV6> for SocketAddr {
    fn from(a: SocketAddrV6) -> SocketAddr {
        SocketAddr::V6(a)
    }
}

impl<I: Into<IpAddr>> From<(I, u16)> for SocketAddr {
    fn from(pieces: (I, u16)) -> SocketAddr {
        SocketAddr::new(pieces.0.into(), pieces.1)
    }
}

// ---- parsing ----

struct Parser<'a> {
    state: &'a [u8],
}

impl<'a> Parser<'a> {
    // Everything here gives up without having read anything.
    fn read_atomically<T, F: FnOnce(&mut Parser<'_>) -> Option<T>>(&mut self, inner: F) -> Option<T> {
        let state = self.state;
        let result = inner(self);
        if result.is_none() {
            self.state = state;
        }
        result
    }

    fn read_given(&mut self, target: u8) -> Option<()> {
        if self.state.first() != Some(&target) {
            return None;
        }
        self.state = &self.state[1..];
        Some(())
    }

    fn read_digit(&mut self, radix: u32) -> Option<u32> {
        let d = (*self.state.first()? as char).to_digit(radix)?;
        self.state = &self.state[1..];
        Some(d)
    }

    fn read_number(&mut self, radix: u32, max_digits: u32, limit: u64, allow_zero_prefix: bool) -> Option<u32> {
        self.read_atomically(|p| {
            let first = p.read_digit(radix)?;
            let mut result = first as u64;
            let mut count = 1;
            while let Some(d) = p.read_digit(radix) {
                if count >= max_digits {
                    return None;
                }
                result = result * radix as u64 + d as u64;
                count += 1;
                if result > limit {
                    return None;
                }
            }
            if !allow_zero_prefix && first == 0 && count > 1 { None } else { Some(result as u32) }
        })
    }

    fn read_ipv4_addr(&mut self) -> Option<Ipv4Addr> {
        self.read_atomically(|p| {
            let mut bits = 0;
            for i in 0..4 {
                if i > 0 {
                    p.read_given(b'.')?;
                }
                bits = bits << 8 | p.read_number(10, 3, 255, false)?;
            }
            Some(Ipv4Addr { bits })
        })
    }

    // Up to `limit` groups, and whether they ended in an IPv4 address.
    fn read_groups(&mut self, limit: usize) -> (Vec<u16>, bool) {
        let mut groups = Vec::new();
        while groups.len() < limit {
            let first = groups.is_empty();
            if groups.len() + 1 < limit {
                let ipv4 = self.read_atomically(|p| {
                    if !first {
                        p.read_given(b':')?;
                    }
                    p.read_ipv4_addr()
                });
                if let Some(ip) = ipv4 {
                    groups.push((ip.bits >> 16) as u16);
                    groups.push(ip.bits as u16);
                    return (groups, true);
                }
            }
            let group = self.read_atomically(|p| {
                if !first {
                    p.read_given(b':')?;
                }
                p.read_number(16, 4, 0xffff, true)
            });
            match group {
                Some(g) => groups.push(g as u16),
                None => break,
            }
        }
        (groups, false)
    }

    fn read_ipv6_addr(&mut self) -> Option<Ipv6Addr> {
        self.read_atomically(|p| {
            let (mut head, ended) = p.read_groups(8);
            if head.len() < 8 {
                if ended {
                    return None;
                }
                p.read_given(b':')?;
                p.read_given(b':')?;
                let (tail, _) = p.read_groups(7 - head.len());
                head.resize(8 - tail.len(), 0);
                head.extend(tail);
            }
            let mut bits = 0;
            for g in head {
                bits = bits << 16 | g as u128;
            }
            Some(Ipv6Addr { bits })
        })
    }

    fn read_ip_addr(&mut self) -> Option<IpAddr> {
        if let Some(ip) = self.read_ipv4_addr() {
            return Some(IpAddr::V4(ip));
        }
        self.read_ipv6_addr().map(|ip| IpAddr::V6(ip))
    }

    fn read_port(&mut self) -> Option<u16> {
        self.read_given(b':')?;
        self.read_number(10, 1000, 65535, true).map(|n| n as u16)
    }

    fn read_socket_addr_v4(&mut self) -> Option<SocketAddrV4> {
        self.read_atomically(|p| {
            let ip = p.read_ipv4_addr()?;
            Some(SocketAddrV4::new(ip, p.read_port()?))
        })
    }

    fn read_scope(&mut self) -> Option<u32> {
        self.read_atomically(|p| {
            p.read_given(b'%')?;
            p.read_number(10, 1000, 0xffff_ffff, true)
        })
    }

    fn read_socket_addr_v6(&mut self) -> Option<SocketAddrV6> {
        self.read_atomically(|p| {
            p.read_given(b'[')?;
            let ip = p.read_ipv6_addr()?;
            let scope = p.read_scope().unwrap_or(0);
            p.read_given(b']')?;
            Some(SocketAddrV6::new(ip, p.read_port()?, 0, scope))
        })
    }

    fn read_socket_addr(&mut self) -> Option<SocketAddr> {
        if let Some(a) = self.read_socket_addr_v4() {
            return Some(SocketAddr::V4(a));
        }
        self.read_socket_addr_v6().map(|a| SocketAddr::V6(a))
    }

    fn finish<T>(&self, result: Option<T>, kind: AddrKind) -> Result<T, AddrParseError> {
        if self.state.is_empty() { result.ok_or(AddrParseError(kind)) } else { Err(AddrParseError(kind)) }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum AddrKind {
    Ip,
    Ipv4,
    Ipv6,
    Socket,
    SocketV4,
    SocketV6,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddrParseError(AddrKind);

impl fmt::Display for AddrParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self.0 {
            AddrKind::Ip => "invalid IP address syntax",
            AddrKind::Ipv4 => "invalid IPv4 address syntax",
            AddrKind::Ipv6 => "invalid IPv6 address syntax",
            AddrKind::Socket => "invalid socket address syntax",
            AddrKind::SocketV4 => "invalid IPv4 socket address syntax",
            AddrKind::SocketV6 => "invalid IPv6 socket address syntax",
        })
    }
}

impl Error for AddrParseError {}

impl FromStr for IpAddr {
    type Err = AddrParseError;
    fn from_str(s: &str) -> Result<IpAddr, AddrParseError> {
        let mut p = Parser { state: s.as_bytes() };
        let r = p.read_ip_addr();
        p.finish(r, AddrKind::Ip)
    }
}

impl FromStr for Ipv4Addr {
    type Err = AddrParseError;
    fn from_str(s: &str) -> Result<Ipv4Addr, AddrParseError> {
        if s.len() > 15 {
            return Err(AddrParseError(AddrKind::Ipv4));
        }
        let mut p = Parser { state: s.as_bytes() };
        let r = p.read_ipv4_addr();
        p.finish(r, AddrKind::Ipv4)
    }
}

impl FromStr for Ipv6Addr {
    type Err = AddrParseError;
    fn from_str(s: &str) -> Result<Ipv6Addr, AddrParseError> {
        let mut p = Parser { state: s.as_bytes() };
        let r = p.read_ipv6_addr();
        p.finish(r, AddrKind::Ipv6)
    }
}

impl FromStr for SocketAddr {
    type Err = AddrParseError;
    fn from_str(s: &str) -> Result<SocketAddr, AddrParseError> {
        let mut p = Parser { state: s.as_bytes() };
        let r = p.read_socket_addr();
        p.finish(r, AddrKind::Socket)
    }
}

impl FromStr for SocketAddrV4 {
    type Err = AddrParseError;
    fn from_str(s: &str) -> Result<SocketAddrV4, AddrParseError> {
        let mut p = Parser { state: s.as_bytes() };
        let r = p.read_socket_addr_v4();
        p.finish(r, AddrKind::SocketV4)
    }
}

impl FromStr for SocketAddrV6 {
    type Err = AddrParseError;
    fn from_str(s: &str) -> Result<SocketAddrV6, AddrParseError> {
        let mut p = Parser { state: s.as_bytes() };
        let r = p.read_socket_addr_v6();
        p.finish(r, AddrKind::SocketV6)
    }
}

// ---- names to addresses ----

pub trait ToSocketAddrs {
    type Iter;
    fn to_socket_addrs(&self) -> io::Result<std::vec::IntoIter<SocketAddr>>;
}

fn one(a: SocketAddr) -> io::Result<std::vec::IntoIter<SocketAddr>> {
    Ok(vec![a].into_iter())
}

#[rb("Rust::Sys.lookup($1)")]
fn lookup(host: &str) -> Result<Vec<String>, String>;

fn resolve(host: &str, port: u16) -> io::Result<std::vec::IntoIter<SocketAddr>> {
    if let Ok(ip) = host.parse::<IpAddr>() {
        return one(SocketAddr::new(ip, port));
    }
    match lookup(host) {
        Ok(ips) => {
            let all: Vec<SocketAddr> = ips.iter().map(|ip| SocketAddr::new(ip.parse::<IpAddr>().unwrap(), port)).collect();
            Ok(all.into_iter())
        }
        Err(why) => Err(io::Error::new(ErrorKind::Uncategorized, format!("failed to lookup address information: {}", why))),
    }
}

impl ToSocketAddrs for SocketAddr {
    type Iter = std::vec::IntoIter<SocketAddr>;
    fn to_socket_addrs(&self) -> io::Result<std::vec::IntoIter<SocketAddr>> {
        one(*self)
    }
}

impl ToSocketAddrs for SocketAddrV4 {
    type Iter = std::vec::IntoIter<SocketAddr>;
    fn to_socket_addrs(&self) -> io::Result<std::vec::IntoIter<SocketAddr>> {
        one(SocketAddr::V4(*self))
    }
}

impl ToSocketAddrs for SocketAddrV6 {
    type Iter = std::vec::IntoIter<SocketAddr>;
    fn to_socket_addrs(&self) -> io::Result<std::vec::IntoIter<SocketAddr>> {
        one(SocketAddr::V6(*self))
    }
}

impl ToSocketAddrs for (IpAddr, u16) {
    type Iter = std::vec::IntoIter<SocketAddr>;
    fn to_socket_addrs(&self) -> io::Result<std::vec::IntoIter<SocketAddr>> {
        one(SocketAddr::new(self.0, self.1))
    }
}

impl ToSocketAddrs for (Ipv4Addr, u16) {
    type Iter = std::vec::IntoIter<SocketAddr>;
    fn to_socket_addrs(&self) -> io::Result<std::vec::IntoIter<SocketAddr>> {
        one(SocketAddr::new(IpAddr::V4(self.0), self.1))
    }
}

impl ToSocketAddrs for (Ipv6Addr, u16) {
    type Iter = std::vec::IntoIter<SocketAddr>;
    fn to_socket_addrs(&self) -> io::Result<std::vec::IntoIter<SocketAddr>> {
        one(SocketAddr::new(IpAddr::V6(self.0), self.1))
    }
}

impl ToSocketAddrs for (&str, u16) {
    type Iter = std::vec::IntoIter<SocketAddr>;
    fn to_socket_addrs(&self) -> io::Result<std::vec::IntoIter<SocketAddr>> {
        resolve(self.0, self.1)
    }
}

impl ToSocketAddrs for (String, u16) {
    type Iter = std::vec::IntoIter<SocketAddr>;
    fn to_socket_addrs(&self) -> io::Result<std::vec::IntoIter<SocketAddr>> {
        resolve(&self.0, self.1)
    }
}

impl ToSocketAddrs for str {
    type Iter = std::vec::IntoIter<SocketAddr>;
    fn to_socket_addrs(&self) -> io::Result<std::vec::IntoIter<SocketAddr>> {
        if let Ok(a) = self.parse::<SocketAddr>() {
            return one(a);
        }
        let (host, port) = match self.rsplit_once(':') {
            Some(x) => x,
            None => return Err(plain_error(ErrorKind::InvalidInput, "invalid socket address")),
        };
        match port.parse::<u16>() {
            Ok(port) => resolve(host, port),
            Err(_) => Err(plain_error(ErrorKind::InvalidInput, "invalid port value")),
        }
    }
}

impl ToSocketAddrs for String {
    type Iter = std::vec::IntoIter<SocketAddr>;
    fn to_socket_addrs(&self) -> io::Result<std::vec::IntoIter<SocketAddr>> {
        self.as_str().to_socket_addrs()
    }
}

impl ToSocketAddrs for [SocketAddr] {
    type Iter = std::vec::IntoIter<SocketAddr>;
    fn to_socket_addrs(&self) -> io::Result<std::vec::IntoIter<SocketAddr>> {
        Ok(self.to_vec().into_iter())
    }
}

impl<T: ToSocketAddrs + ?Sized> ToSocketAddrs for &T {
    type Iter = std::vec::IntoIter<SocketAddr>;
    fn to_socket_addrs(&self) -> io::Result<std::vec::IntoIter<SocketAddr>> {
        (**self).to_socket_addrs()
    }
}

fn each_addr<A: ToSocketAddrs, T, F: Fn(&SocketAddr) -> io::Result<T>>(addr: A, f: F) -> io::Result<T> {
    let mut last = None;
    for a in addr.to_socket_addrs()? {
        match f(&a) {
            Ok(x) => return Ok(x),
            Err(e) => last = Some(e),
        }
    }
    Err(last.unwrap_or(plain_error(ErrorKind::InvalidInput, "could not resolve to any addresses")))
}

// ---- sockets ----

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Shutdown {
    Read,
    Write,
    Both,
}

#[rb("Rust::Sys.connect($1, $2, $3)")]
fn connect(ip: &str, port: u16, limit: Option<u128>) -> Result<Handle, i32>;
#[rb("Rust::Sys.listen($1, $2)")]
fn listen(ip: &str, port: u16) -> Result<Handle, i32>;
#[rb("Rust::Sys.accept($1)")]
fn accept(h: &Handle) -> Result<(Handle, (String, u16, u32)), i32>;
#[rb("Rust::Sys.udp($1, $2)")]
fn udp(ip: &str, port: u16) -> Result<Handle, i32>;
#[rb("Rust::Sys.udp_connect($1, $2, $3)")]
fn udp_connect(h: &Handle, ip: &str, port: u16) -> Result<(), i32>;
#[rb("Rust::Sys.send_to($1, $2, $3, $4)")]
fn send_to(h: &Handle, bytes: &[u8], ip: &str, port: u16) -> Result<usize, i32>;
#[rb("Rust::Sys.receive($1, $2, $3)")]
fn receive(h: &Handle, n: usize, peek: bool) -> Result<(Vec<u8>, (String, u16, u32)), i32>;
#[rb("Rust::Sys.socket_name($1, $2)")]
fn socket_name(h: &Handle, peer: bool) -> Result<(String, u16, u32), i32>;
#[rb("Rust::Sys.shutdown($1, $2)")]
fn shutdown(h: &Handle, how: &str) -> Result<(), i32>;
#[rb("Rust::Sys.set_timeout($1, $2, $3)")]
fn set_timeout(h: &Handle, which: &str, ns: Option<u128>);
#[rb("Rust::Sys.timeout($1, $2)")]
fn timeout(h: &Handle, which: &str) -> Option<u128>;
#[rb("Rust::Sys.set_nonblocking($1, $2)")]
pub fn nonblocking(h: &Handle, on: bool) -> Result<(), i32>;
#[rb("Rust::Sys.sockopt($1, $2)")]
fn sockopt(h: &Handle, name: &str) -> Result<u32, i32>;
#[rb("Rust::Sys.membership($1, $2, $3, $4)")]
fn membership(h: &Handle, join: bool, group: &[u8], interface: &[u8]) -> Result<(), i32>;
#[rb("Rust::Sys.set_sockopt($1, $2, $3)")]
fn set_sockopt(h: &Handle, name: &str, value: u32) -> Result<(), i32>;
#[rb("$1.fileno")]
fn fileno(h: &Handle) -> i32;

fn name_of(raw: (String, u16, u32)) -> SocketAddr {
    match raw.0.parse::<IpAddr>().unwrap() {
        IpAddr::V4(ip) => SocketAddr::V4(SocketAddrV4::new(ip, raw.1)),
        IpAddr::V6(ip) => SocketAddr::V6(SocketAddrV6::new(ip, raw.1, 0, raw.2)),
    }
}

fn to_ns(d: Option<Duration>) -> io::Result<Option<u128>> {
    match d {
        Some(d) if d.is_zero() => Err(plain_error(ErrorKind::InvalidInput, "cannot set a 0 duration timeout")),
        Some(d) => Ok(Some(d.as_nanos())),
        None => Ok(None),
    }
}

fn to_duration(ns: Option<u128>) -> Option<Duration> {
    ns.map(|n| Duration::from_nanos_u128(n))
}

pub struct TcpStream {
    handle: Handle,
}

// Unix sockets share these.
pub fn limit(h: &Handle, which: &str, dur: Option<Duration>) -> io::Result<()> {
    set_timeout(h, which, to_ns(dur)?);
    Ok(())
}

pub fn limit_of(h: &Handle, which: &str) -> Option<Duration> {
    to_duration(timeout(h, which))
}

pub fn error_of(h: &Handle) -> io::Result<Option<io::Error>> {
    let code = check(sockopt(h, "error"))?;
    Ok(if code == 0 { None } else { Some(io::Error::from_raw_os_error(code as i32)) })
}

pub fn shut(h: &Handle, how: Shutdown) -> io::Result<()> {
    check(shutdown(h, match how {
        Shutdown::Read => "read",
        Shutdown::Write => "write",
        Shutdown::Both => "both",
    }))
}

impl TcpStream {
    pub fn connect<A: ToSocketAddrs>(addr: A) -> io::Result<TcpStream> {
        each_addr(addr, |a| Ok(TcpStream { handle: check(connect(&a.ip().to_string(), a.port(), None))? }))
    }

    pub fn connect_timeout(addr: &SocketAddr, timeout: Duration) -> io::Result<TcpStream> {
        let limit = to_ns(Some(timeout))?;
        match connect(&addr.ip().to_string(), addr.port(), limit) {
            Ok(handle) => Ok(TcpStream { handle }),
            Err(-2) => Err(plain_error(ErrorKind::TimedOut, "connection timed out")),
            Err(code) => check(Err(code)),
        }
    }

    pub fn shutdown(&self, how: Shutdown) -> io::Result<()> {
        shut(&self.handle, how)
    }

    pub fn peek(&self, buf: &mut [u8]) -> io::Result<usize> {
        let (bytes, _) = check(receive(&self.handle, buf.len(), true))?;
        buf[..bytes.len()].copy_from_slice(&bytes);
        Ok(bytes.len())
    }

    pub fn set_nodelay(&self, on: bool) -> io::Result<()> {
        check(set_sockopt(&self.handle, "nodelay", on as u32))
    }

    pub fn nodelay(&self) -> io::Result<bool> {
        Ok(check(sockopt(&self.handle, "nodelay"))? != 0)
    }

    pub fn peer_addr(&self) -> io::Result<SocketAddr> {
        Ok(name_of(check(socket_name(&self.handle, true))?))
    }

    pub fn set_read_timeout(&self, dur: Option<Duration>) -> io::Result<()> {
        limit(&self.handle, "read", dur)
    }

    pub fn set_write_timeout(&self, dur: Option<Duration>) -> io::Result<()> {
        limit(&self.handle, "write", dur)
    }

    pub fn read_timeout(&self) -> io::Result<Option<Duration>> {
        Ok(limit_of(&self.handle, "read"))
    }

    pub fn write_timeout(&self) -> io::Result<Option<Duration>> {
        Ok(limit_of(&self.handle, "write"))
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        Ok(name_of(check(socket_name(&self.handle, false))?))
    }

    pub fn try_clone(&self) -> io::Result<TcpStream> {
        Ok(TcpStream { handle: check(io::duplicate(&self.handle))? })
    }

    pub fn set_nonblocking(&self, on: bool) -> io::Result<()> {
        check(nonblocking(&self.handle, on))
    }

    pub fn set_ttl(&self, ttl: u32) -> io::Result<()> {
        check(set_sockopt(&self.handle, "ttl", ttl))
    }

    pub fn ttl(&self) -> io::Result<u32> {
        check(sockopt(&self.handle, "ttl"))
    }

    pub fn take_error(&self) -> io::Result<Option<io::Error>> {
        error_of(&self.handle)
    }
}

impl fmt::Debug for TcpStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut b = f.debug_struct("TcpStream");
        if let Ok(a) = self.local_addr() {
            b.field("addr", &a);
        }
        if let Ok(a) = self.peer_addr() {
            b.field("peer", &a);
        }
        b.field("fd", &fileno(&self.handle)).finish()
    }
}

impl Read for TcpStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        io::read_into(&self.handle, buf)
    }

    fn read_vectored(&mut self, bufs: &mut [io::IoSliceMut<'_>]) -> io::Result<usize> {
        io::read_each(self, bufs)
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
        io::read_rest(&self.handle, buf)
    }

    fn read_to_string(&mut self, buf: &mut String) -> io::Result<usize> {
        io::append_to_string(buf, |b| self.read_to_end(b))
    }
}

impl Write for TcpStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        io::write_from(&self.handle, buf)
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[io::IoSlice<'_>]) -> io::Result<usize> {
        io::write_each(self, bufs)
    }

    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> io::Result<()> {
        self.write_all(args.as_bytes())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Read for &TcpStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        io::read_into(&self.handle, buf)
    }

    fn read_vectored(&mut self, bufs: &mut [io::IoSliceMut<'_>]) -> io::Result<usize> {
        io::read_each(self, bufs)
    }

    fn read_to_end(&mut self, buf: &mut Vec<u8>) -> io::Result<usize> {
        io::read_rest(&self.handle, buf)
    }

    fn read_to_string(&mut self, buf: &mut String) -> io::Result<usize> {
        io::append_to_string(buf, |b| self.read_to_end(b))
    }
}

impl Write for &TcpStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        io::write_from(&self.handle, buf)
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn write_vectored(&mut self, bufs: &[io::IoSlice<'_>]) -> io::Result<usize> {
        io::write_each(self, bufs)
    }

    fn write_fmt(&mut self, args: fmt::Arguments<'_>) -> io::Result<()> {
        self.write_all(args.as_bytes())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub struct TcpListener {
    handle: Handle,
}

impl TcpListener {
    pub fn set_only_v6(&self, on: bool) -> io::Result<()> {
        check(set_sockopt(&self.handle, "only_v6", on as u32))
    }

    pub fn only_v6(&self) -> io::Result<bool> {
        Ok(check(sockopt(&self.handle, "only_v6"))? != 0)
    }

    pub fn bind<A: ToSocketAddrs>(addr: A) -> io::Result<TcpListener> {
        each_addr(addr, |a| Ok(TcpListener { handle: check(listen(&a.ip().to_string(), a.port()))? }))
    }

    pub fn accept(&self) -> io::Result<(TcpStream, SocketAddr)> {
        let (handle, from) = check(accept(&self.handle))?;
        Ok((TcpStream { handle }, name_of(from)))
    }

    pub fn incoming(&self) -> Incoming<'_> {
        Incoming { listener: self }
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        Ok(name_of(check(socket_name(&self.handle, false))?))
    }

    pub fn try_clone(&self) -> io::Result<TcpListener> {
        Ok(TcpListener { handle: check(io::duplicate(&self.handle))? })
    }

    pub fn set_nonblocking(&self, on: bool) -> io::Result<()> {
        check(nonblocking(&self.handle, on))
    }

    pub fn set_ttl(&self, ttl: u32) -> io::Result<()> {
        check(set_sockopt(&self.handle, "ttl", ttl))
    }

    pub fn ttl(&self) -> io::Result<u32> {
        check(sockopt(&self.handle, "ttl"))
    }

    pub fn take_error(&self) -> io::Result<Option<io::Error>> {
        error_of(&self.handle)
    }
}

impl fmt::Debug for TcpListener {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut b = f.debug_struct("TcpListener");
        if let Ok(a) = self.local_addr() {
            b.field("addr", &a);
        }
        b.field("fd", &fileno(&self.handle)).finish()
    }
}

#[derive(Debug)]
pub struct Incoming<'a> {
    listener: &'a TcpListener,
}

impl<'a> Iterator for Incoming<'a> {
    type Item = io::Result<TcpStream>;
    fn next(&mut self) -> Option<io::Result<TcpStream>> {
        Some(self.listener.accept().map(|p| p.0))
    }
}

pub struct UdpSocket {
    handle: Handle,
}

impl UdpSocket {
    pub fn bind<A: ToSocketAddrs>(addr: A) -> io::Result<UdpSocket> {
        each_addr(addr, |a| Ok(UdpSocket { handle: check(udp(&a.ip().to_string(), a.port()))? }))
    }

    pub fn connect<A: ToSocketAddrs>(&self, addr: A) -> io::Result<()> {
        each_addr(addr, |a| check(udp_connect(&self.handle, &a.ip().to_string(), a.port())))
    }

    fn fetch(&self, buf: &mut [u8], peek: bool) -> io::Result<(usize, SocketAddr)> {
        let (bytes, from) = check(receive(&self.handle, buf.len(), peek))?;
        buf[..bytes.len()].copy_from_slice(&bytes);
        Ok((bytes.len(), name_of(from)))
    }

    pub fn recv_from(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        self.fetch(buf, false)
    }

    pub fn peek_from(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        self.fetch(buf, true)
    }

    pub fn recv(&self, buf: &mut [u8]) -> io::Result<usize> {
        self.fetch(buf, false).map(|r| r.0)
    }

    pub fn peek(&self, buf: &mut [u8]) -> io::Result<usize> {
        self.fetch(buf, true).map(|r| r.0)
    }

    pub fn send_to<A: ToSocketAddrs>(&self, buf: &[u8], addr: A) -> io::Result<usize> {
        match addr.to_socket_addrs()?.next() {
            Some(a) => check(send_to(&self.handle, buf, &a.ip().to_string(), a.port())),
            None => Err(plain_error(ErrorKind::InvalidInput, "no addresses to send data to")),
        }
    }

    pub fn send(&self, buf: &[u8]) -> io::Result<usize> {
        io::write_from(&self.handle, buf)
    }

    pub fn set_broadcast(&self, on: bool) -> io::Result<()> {
        check(set_sockopt(&self.handle, "broadcast", on as u32))
    }

    pub fn set_multicast_loop_v4(&self, on: bool) -> io::Result<()> {
        check(set_sockopt(&self.handle, "loop_v4", on as u32))
    }

    pub fn multicast_loop_v4(&self) -> io::Result<bool> {
        Ok(check(sockopt(&self.handle, "loop_v4"))? != 0)
    }

    pub fn set_multicast_ttl_v4(&self, ttl: u32) -> io::Result<()> {
        check(set_sockopt(&self.handle, "ttl_v4", ttl))
    }

    pub fn multicast_ttl_v4(&self) -> io::Result<u32> {
        check(sockopt(&self.handle, "ttl_v4"))
    }

    pub fn set_multicast_loop_v6(&self, on: bool) -> io::Result<()> {
        check(set_sockopt(&self.handle, "loop_v6", on as u32))
    }

    pub fn multicast_loop_v6(&self) -> io::Result<bool> {
        Ok(check(sockopt(&self.handle, "loop_v6"))? != 0)
    }

    pub fn join_multicast_v4(&self, group: &Ipv4Addr, interface: &Ipv4Addr) -> io::Result<()> {
        check(membership(&self.handle, true, &group.octets(), &interface.octets()))
    }

    pub fn leave_multicast_v4(&self, group: &Ipv4Addr, interface: &Ipv4Addr) -> io::Result<()> {
        check(membership(&self.handle, false, &group.octets(), &interface.octets()))
    }

    pub fn join_multicast_v6(&self, group: &Ipv6Addr, interface: u32) -> io::Result<()> {
        check(membership(&self.handle, true, &group.octets(), &interface.to_ne_bytes()))
    }

    pub fn leave_multicast_v6(&self, group: &Ipv6Addr, interface: u32) -> io::Result<()> {
        check(membership(&self.handle, false, &group.octets(), &interface.to_ne_bytes()))
    }

    pub fn broadcast(&self) -> io::Result<bool> {
        Ok(check(sockopt(&self.handle, "broadcast"))? != 0)
    }

    pub fn peer_addr(&self) -> io::Result<SocketAddr> {
        Ok(name_of(check(socket_name(&self.handle, true))?))
    }

    pub fn set_read_timeout(&self, dur: Option<Duration>) -> io::Result<()> {
        limit(&self.handle, "read", dur)
    }

    pub fn set_write_timeout(&self, dur: Option<Duration>) -> io::Result<()> {
        limit(&self.handle, "write", dur)
    }

    pub fn read_timeout(&self) -> io::Result<Option<Duration>> {
        Ok(limit_of(&self.handle, "read"))
    }

    pub fn write_timeout(&self) -> io::Result<Option<Duration>> {
        Ok(limit_of(&self.handle, "write"))
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        Ok(name_of(check(socket_name(&self.handle, false))?))
    }

    pub fn try_clone(&self) -> io::Result<UdpSocket> {
        Ok(UdpSocket { handle: check(io::duplicate(&self.handle))? })
    }

    pub fn set_nonblocking(&self, on: bool) -> io::Result<()> {
        check(nonblocking(&self.handle, on))
    }

    pub fn set_ttl(&self, ttl: u32) -> io::Result<()> {
        check(set_sockopt(&self.handle, "ttl", ttl))
    }

    pub fn ttl(&self) -> io::Result<u32> {
        check(sockopt(&self.handle, "ttl"))
    }

    pub fn take_error(&self) -> io::Result<Option<io::Error>> {
        error_of(&self.handle)
    }
}

impl fmt::Debug for UdpSocket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut b = f.debug_struct("UdpSocket");
        if let Ok(a) = self.local_addr() {
            b.field("addr", &a);
        }
        b.field("fd", &fileno(&self.handle)).finish()
    }
}

impl Drop for TcpStream {
    fn drop(&mut self) {
        close(&self.handle);
    }
}

impl Drop for TcpListener {
    fn drop(&mut self) {
        close(&self.handle);
    }
}

impl Drop for UdpSocket {
    fn drop(&mut self) {
        close(&self.handle);
    }
}

