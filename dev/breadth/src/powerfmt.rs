//# powerfmt = "0.2"
use powerfmt::{buf::WriteBuffer, ext::FormatterExt, smart_display::{self, FormatterOptions, Metadata, SmartDisplay}};
use std::fmt;
struct P(u8, u8);
impl SmartDisplay for P {
    type Metadata = ();
    fn metadata(&self, _: FormatterOptions) -> Metadata<'_, Self> { Metadata::new(smart_display::padded_width_of!(self.0, "/", self.1), self, ()) }
    fn fmt_with_metadata(&self, f: &mut fmt::Formatter<'_>, m: Metadata<Self>) -> fmt::Result {
        f.pad_with_width(m.unpadded_width(), format_args!("{}/{}", self.0, self.1))
    }
}
impl fmt::Display for P {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { SmartDisplay::fmt(self, f) }
}
fn main() {
    println!("[{:>8}] [{:<6}] [{}]", P(1, 20), P(3, 4), P(5, 6));
    println!("{}", 12.5f32.rounded_width());
    let mut b = WriteBuffer::<16>::new();
    fmt::Write::write_str(&mut b, "abc").unwrap();
    println!("{:?} {}", b.as_str(), b.remaining_capacity());
}
trait W { fn rounded_width(&self) -> usize; }
impl W for f32 { fn rounded_width(&self) -> usize { self.to_string().metadata(FormatterOptions::default()).unpadded_width() } }
