//! Converts semicolon separated data to tabs, picking and renaming columns.
use csv::{QuoteStyle, ReaderBuilder, StringRecord, Terminator, Trim, WriterBuilder};

fn main() -> csv::Result<()> {
    let input = "id; name ;city\n1; Ann ; Oslo\n2;Bob;\"San; Jose\"\n# a comment\n3;Cid;\n";
    let mut reader = ReaderBuilder::new()
        .delimiter(b';')
        .trim(Trim::All)
        .comment(Some(b'#'))
        .from_reader(input.as_bytes());
    let headers = reader.headers()?.clone();
    let at = |name: &str| headers.iter().position(|h| h == name).expect("no such column");
    let (name, city) = (at("name"), at("city"));

    let mut out = WriterBuilder::new()
        .delimiter(b'\t')
        .quote_style(QuoteStyle::NonNumeric)
        .terminator(Terminator::CRLF)
        .from_writer(Vec::new());
    out.write_record(["row", "who", "where"])?;
    let mut record = StringRecord::new();
    let mut n = 0;
    while reader.read_record(&mut record)? {
        n += 1;
        let place = match &record[city] {
            "" => "unknown",
            other => other,
        };
        out.write_record(&[n.to_string(), record[name].to_uppercase(), place.to_string()])?;
    }
    out.flush()?;
    let bytes = out.into_inner().unwrap();
    println!("{:?}", String::from_utf8_lossy(&bytes));
    println!("{n} rows, headers {}", headers.len());
    Ok(())
}
