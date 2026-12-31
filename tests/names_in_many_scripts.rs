// Names in other scripts, with their marks, and one name in both of its spellings.
#[derive(Debug, Default, Clone, PartialEq)] struct नमस्ते { संख्या: i32, ไม่: String }
#[derive(Debug)] enum Ω { Å(u8), 각, က္က { ကို: u8 } }
trait Tré { fn café(&self) -> i32; const Κλειδί: i32 = 3; } impl Tré for u8 { fn café(&self) -> i32 { Self::Κλειδί + *self as i32 } }
macro_rules! name { ($i:ident) => { stringify!($i) }; ($l:lifetime) => { stringify!($l) } }
fn जोड़<'a>(क्या: &'a str, ज़रा: &'a str) -> String { format!("{क्या}+{ज़रा}{क्या:>w$}", w = 5) }
mod ключ { pub static ЁЖ: i32 = 7; pub fn й() -> i32 { ЁЖ } }
fn main() {
    let नमस्कार = 5; let ไม่ = String::from("x"); let नम = 1; let नमस् = 2; let mut h = नमस्ते { संख्या: नमस्कार, ไม่ }; h.संख्या += नम + नमस्; println!("{h:?} {} {}", h.ไม่, h.clone() == h);
    let café = 1; let café = café + 1; println!("{} {} {café}", café, café); println!("{} {}", name!(café).len(), name!(ไม่));
    println!("{:?} {:?} {:?}", Ω::Å(1), Ω::각, Ω::က္က { ကို: 2 }); if let Ω::Å(n) = Ω::Å(4) { println!("{n}"); } println!("{}", 4u8.café());
    println!("{} {} {}", जोड़("a", "b"), ключ::й(), ключ::ЁЖ); let f = |x‌y: i32| x‌y * 2; println!("{}", f(4)); let が = [1, 2]; println!("{} {}", が[1], が.len()); let mut र्क = vec![1]; र्क.push(2); let g = move || { र्क[0] + र्क.iter().sum::<i32>() }; println!("{}", g());
    'ब्लॉक: loop { loop { break 'ब्लॉक; } } println!("{}", name!('ब्लॉक)); println!("é→{}…{ไม่}", नमस्कार, ไม่ = "z"); let r#नमस्त = 3; println!("{r}", r = नमस्त);
}
