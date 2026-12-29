//# untrusted = "0.9"
use untrusted::{EndOfInput, Input, Reader};
fn number(r: &mut Reader) -> Result<u32, EndOfInput> {
    let mut n = 0;
    while !r.at_end() && !r.peek(b',') {
        n = n * 10 + u32::from(r.read_byte()? - b'0');
    }
    Ok(n)
}
fn main() {
    let r = Input::from(b"12,34").read_all(EndOfInput, |r| {
        let a = number(r)?;
        r.skip(1)?;
        Ok((a, number(r)?))
    });
    println!("{r:?}");
    println!("{:?}", Input::from(b"1").read_all("left", |_| Ok::<(), _>(())));
}
