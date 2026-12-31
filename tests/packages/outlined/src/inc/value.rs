{
    #[path = "near.rs"]
    mod n;
    n::hello();
    std::net::Ipv4Addr::LOCALHOST.octets()[0]
}
