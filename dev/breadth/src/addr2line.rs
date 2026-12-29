//# addr2line = { version = "0.27", default-features = false }
//# gimli = { version = "0.34", features = ["write"] }
use addr2line::Context;
use gimli::write::{Address, AttributeValue, Dwarf, EndianVec, LineProgram, LineString, Sections, Unit};
use gimli::{Encoding, EndianSlice, Format, LineEncoding, LittleEndian};
fn main() {
    let encoding = Encoding { format: Format::Dwarf32, version: 4, address_size: 8 };
    let mut dwarf = Dwarf::new();
    let mut p = LineProgram::new(encoding, LineEncoding::default(), LineString::String(b"/src".to_vec()), None, LineString::String(b"a.c".to_vec()), None);
    let dir = p.default_directory();
    let f = p.add_file(LineString::String(b"a.c".to_vec()), dir, None);
    p.begin_sequence(Some(Address::Constant(0x1000)));
    for (off, line) in [(0, 10), (8, 12)] { p.row().address_offset = off; p.row().file = f; p.row().line = line; p.generate_row(); }
    p.end_sequence(16);
    let id = dwarf.units.add(Unit::new(encoding, p));
    let unit = dwarf.units.get_mut(id);
    let root = unit.root();
    unit.get_mut(root).set(gimli::DW_AT_low_pc, AttributeValue::Address(Address::Constant(0x1000)));
    unit.get_mut(root).set(gimli::DW_AT_high_pc, AttributeValue::Udata(16));
    let mut s = Sections::new(EndianVec::new(LittleEndian));
    dwarf.write(&mut s).unwrap();
    let dwarf = gimli::Dwarf::load(|id| Ok::<_, gimli::Error>(EndianSlice::new(s.get(id).map_or(&[][..], |s| s.slice()), LittleEndian))).unwrap();
    let ctx = Context::from_dwarf(dwarf).unwrap();
    for a in [0x1000, 0x1009, 0x2000] { println!("{:?}", ctx.find_location(a).unwrap().map(|l| (l.file.map(str::to_string), l.line))) }
}
