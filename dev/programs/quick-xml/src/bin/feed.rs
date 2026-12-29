//! Reads a little feed event by event, and writes one.
use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event};
use quick_xml::{Reader, Writer};
use std::error::Error;

const FEED: &str = r#"<?xml version="1.0"?>
<feed lang="en">
  <!-- two items -->
  <item id="1" hot="yes"><title>Rust &amp; Ruby</title><score>9</score></item>
  <item id="2"><title><![CDATA[a < b]]></title><empty/></item>
</feed>"#;

#[derive(Debug, Default)]
struct Item {
    id: u32,
    title: String,
    tags: Vec<String>,
}

fn read(xml: &str) -> Result<Vec<Item>, Box<dyn Error>> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let (mut items, mut path) = (Vec::new(), Vec::new());
    loop {
        match reader.read_event()? {
            Event::Start(e) => {
                let name = String::from_utf8(e.name().as_ref().to_vec())?;
                if name == "item" {
                    let mut item = Item::default();
                    for a in e.attributes() {
                        let a = a?;
                        match a.key.as_ref() {
                            b"id" => item.id = a.unescape_value()?.parse()?,
                            other => item.tags.push(format!("{}={}", std::str::from_utf8(other)?, a.unescape_value()?)),
                        }
                    }
                    items.push(item);
                }
                path.push(name);
            }
            Event::End(_) => {
                path.pop();
            }
            Event::Text(t) if path.last().is_some_and(|p| p == "title") => items.last_mut().unwrap().title += &t.unescape()?,
            Event::CData(t) => items.last_mut().unwrap().title += std::str::from_utf8(&t)?,
            Event::Empty(e) => println!("empty {:?} in {}", String::from_utf8_lossy(e.name().as_ref()), path.join("/")),
            Event::Comment(c) => println!("comment {:?}", c.unescape()?),
            Event::Eof => return Ok(items),
            _ => {}
        }
    }
}

fn write(items: &[Item]) -> Result<String, Box<dyn Error>> {
    let mut w = Writer::new_with_indent(Vec::new(), b' ', 2);
    w.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))?;
    w.write_event(Event::Start(BytesStart::new("list")))?;
    for i in items {
        let mut start = BytesStart::new("entry");
        start.push_attribute(("n", i.id.to_string().as_str()));
        w.write_event(Event::Start(start))?;
        w.write_event(Event::Text(BytesText::new(&i.title)))?;
        w.write_event(Event::End(BytesEnd::new("entry")))?;
    }
    w.create_element("total").with_attribute(("kind", "count")).write_empty()?;
    w.write_event(Event::End(BytesEnd::new("list")))?;
    Ok(String::from_utf8(w.into_inner())?)
}

fn main() -> Result<(), Box<dyn Error>> {
    let items = read(FEED)?;
    for i in &items {
        println!("{i:?}");
    }
    println!("{}", write(&items)?);
    println!("{}", read("<a><b></a>").unwrap_err());
    Ok(())
}
