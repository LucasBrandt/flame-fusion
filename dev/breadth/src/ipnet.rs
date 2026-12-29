//# ipnet = "2"
use ipnet::{IpNet, Ipv4Net, Ipv6Net};
use std::net::Ipv4Addr;
fn main() {
    let net: Ipv4Net = "10.1.1.0/24".parse().unwrap();
    println!("{} {} {}", net.network(), net.broadcast(), net.netmask());
    println!("{:?}", net.subnets(26).unwrap().map(|n| n.to_string()).collect::<Vec<_>>());
    println!("{} {:?}", net.contains(&Ipv4Addr::new(10, 1, 1, 9)), net.hosts().nth(3));
    println!("{:?}", Ipv4Net::aggregate(&vec!["10.0.0.0/25".parse().unwrap(), "10.0.0.128/25".parse().unwrap()]));
    println!("{:?} {}", "fd00::/32".parse::<Ipv6Net>().unwrap().supernet(), "x/3".parse::<IpNet>().unwrap_err());
}
