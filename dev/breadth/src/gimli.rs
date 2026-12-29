//# gimli = { version = "0.34", features = ["write"] }
use gimli::{write::{self, AttributeValue, EndianVec, LineProgram, Sections}, Encoding, Format, LittleEndian, Reader};
fn main() {
    let encoding = Encoding { format: Format::Dwarf32, version: 5, address_size: 8 };
    let mut dwarf = write::Dwarf::new();
    let id = dwarf.units.add(write::Unit::new(encoding, LineProgram::none()));
    let unit = dwarf.units.get_mut(id);
    let root = unit.root();
    unit.get_mut(root).set(gimli::DW_AT_name, AttributeValue::String(b"main.c".to_vec()));
    let c = unit.add(root, gimli::DW_TAG_base_type);
    unit.get_mut(c).set(gimli::DW_AT_byte_size, AttributeValue::Udata(4));
    let mut sections = Sections::new(EndianVec::new(LittleEndian));
    dwarf.write(&mut sections).unwrap();
    let load = |id: gimli::SectionId| -> Result<_, gimli::Error> { Ok(gimli::EndianSlice::new(sections.get(id).map_or(&[][..], |s| s.slice()), LittleEndian)) };
    let dwarf = gimli::Dwarf::load(load).unwrap();
    let mut it = dwarf.units();
    while let Some(h) = it.next().unwrap() {
        let unit = dwarf.unit(h).unwrap();
        let mut es = unit.entries();
        while let Some(e) = es.next_dfs().unwrap() {
            println!("{}", e.tag());
            for a in e.attrs() { println!("  {} {}", a.name(), dwarf.attr_string(&unit, a.value()).map_or("-".into(), |s| s.to_string().unwrap().to_string())) }
        }
    }
    println!("{:?}", gimli::EndianSlice::new(&[0x80, 1], LittleEndian).read_uleb128());
}
