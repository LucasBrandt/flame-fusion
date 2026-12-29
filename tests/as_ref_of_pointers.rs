use std::borrow::Cow; use std::rc::Rc; use std::net::*; use std::mem::{size_of, align_of};
struct B([u8]);
impl AsRef<B> for str { fn as_ref(&self) -> &B { unsafe { &*(self.as_bytes() as *const [u8] as *const B) } } }
impl AsRef<B> for B { fn as_ref(&self) -> &B { self } }
struct D<'a> { i: Cow<'a, str>, b: Box<str>, r: Rc<str> }
fn main() {
    let d = D { i: Cow::Borrowed("2.5"), b: "7".into(), r: "8".into() };
    let f: Option<f64> = d.i.as_ref().parse().ok();
    println!("{:?} {}", f, d.i.as_ref().len());
    println!("{} {}", d.b.as_ref().len(), d.r.as_ref().len());
    let b: &B = "abc".as_ref(); println!("{}", b.0.len());
    println!("{:?}", [size_of::<Ipv4Addr>(), size_of::<Ipv6Addr>(), size_of::<IpAddr>(), size_of::<SocketAddr>(), size_of::<SocketAddrV4>(), size_of::<SocketAddrV6>(), size_of::<Option<SocketAddr>>(), size_of::<Option<IpAddr>>(), size_of::<(SocketAddrV4, u8)>(), align_of::<SocketAddr>(), align_of::<Ipv6Addr>(), size_of::<Option<Ipv4Addr>>()]);
}
