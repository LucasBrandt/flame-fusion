#[derive(Debug)]
enum Align<Packed> { Packed(Packed), Other(u8) }
#[derive(Debug)]
struct Sp<T> { t: T }
struct R<Packed> { a: Option<Sp<Align<Packed>>> }
impl<Packed> R<Packed> {
    fn get(&self) -> Option<&Packed> {
        use Align::*;
        if let Some(Sp { t: Packed(p) }) = &self.a { Some(p) } else { None }
    }
}
fn main() { println!("{:?} {:?}", R { a: Some(Sp { t: Align::Packed(3) }) }.get(), R::<i32> { a: Some(Sp { t: Align::Other(3) }) }.get()); }
