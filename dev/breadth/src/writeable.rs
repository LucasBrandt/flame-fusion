//# writeable = "0.6"
use writeable::{assert_writeable_eq, LengthHint, Writeable};
use std::fmt;
struct Welcome<'s> { name: &'s str }
impl Writeable for Welcome<'_> {
    fn write_to<W: fmt::Write + ?Sized>(&self, sink: &mut W) -> fmt::Result {
        sink.write_str("Hello, ")?;
        sink.write_str(self.name)?;
        sink.write_char('!')
    }
    fn writeable_length_hint(&self) -> LengthHint { LengthHint::exact(8 + self.name.len()) }
}
writeable::impl_display_with_writeable!(Welcome<'_>);
fn main() {
    let w = Welcome { name: "Alice" };
    assert_writeable_eq!(w, "Hello, Alice!");
    println!("{w} {:?} {}", w.writeable_length_hint(), w.write_to_string());
    println!("{:?}", writeable::cmp_str(&w, "Hello, Bob"));
    println!("{} {:?}", (-120i32).write_to_string(), 5u8.writeable_length_hint());
}
