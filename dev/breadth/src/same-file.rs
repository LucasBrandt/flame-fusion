//# same-file = "1"
use same_file::{is_same_file, Handle};
fn main() -> std::io::Result<()> {
    let p = std::env::temp_dir().join(format!("same-file-{}", std::process::id()));
    std::fs::write(&p, "x")?;
    println!("{}", is_same_file(&p, p.parent().unwrap().join(".").join(p.file_name().unwrap()))?);
    println!("{}", is_same_file(&p, "/")?);
    println!("{}", Handle::from_path(&p)? == Handle::from_path(&p)?);
    std::fs::remove_file(&p)?;
    println!("{:?}", is_same_file(&p, &p).unwrap_err().kind());
    Ok(())
}
