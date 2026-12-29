//# matchit = "0.9"
use matchit::Router;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut router = Router::new();
    router.insert("/home", "Welcome!")?;
    router.insert("/users/{id}", "A User")?;
    router.insert("/files/{*path}", "file")?;
    let m = router.at("/users/978")?;
    println!("{:?} {}", m.params.get("id"), m.value);
    println!("{:?}", router.at("/files/a/b.txt")?.params.iter().collect::<Vec<_>>());
    println!("{:?} {}", router.at("/nope").is_err(), router.insert("/users/{name}", "x").unwrap_err());
    Ok(())
}
