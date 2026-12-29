//# object = { version = "0.41", features = ["write"] }
use object::{write, Architecture, BinaryFormat, Endianness, Object, ObjectSection, ObjectSymbol, SymbolFlags, SymbolKind, SymbolScope};
fn main() {
    let mut o = write::Object::new(BinaryFormat::Elf, Architecture::X86_64, Endianness::Little);
    let text = o.section_id(write::StandardSection::Text);
    let at = o.append_section_data(text, &[0x90, 0xc3], 16);
    o.add_symbol(write::Symbol { name: b"main".to_vec(), value: at, size: 2, kind: SymbolKind::Text, scope: SymbolScope::Dynamic, weak: false, section: write::SymbolSection::Section(text), flags: SymbolFlags::None });
    let bytes = o.write().unwrap();
    println!("{} {:?}", bytes.len(), &bytes[..4]);
    let f = object::File::parse(&*bytes).unwrap();
    println!("{:?} {:?} {}", f.format(), f.architecture(), f.is_little_endian());
    for s in f.sections() { println!("{:?} {:?} {}", s.name(), s.kind(), s.size()) }
    for s in f.symbols() { println!("{:?} {:?} {}", s.name(), s.kind(), s.is_global()) }
    println!("{}", object::File::parse(&b"nothing at all here"[..]).unwrap_err());
}
