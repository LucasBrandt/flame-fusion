//! Prints job results as a table, with durations people can read.
use comfy_table::modifiers::UTF8_ROUND_CORNERS;
use comfy_table::presets::{ASCII_MARKDOWN, UTF8_FULL};
use comfy_table::{Cell, CellAlignment, ContentArrangement, Row, Table};
use humantime::{format_duration, format_rfc3339_seconds, parse_duration, parse_rfc3339};
use std::time::{Duration, UNIX_EPOCH};

fn main() {
    let jobs = [("build", 0, 95_250u64), ("test", 1, 3_723_000), ("deploy to production", 0, 640)];
    let mut table = Table::new();
    table.load_preset(UTF8_FULL).apply_modifier(UTF8_ROUND_CORNERS).set_content_arrangement(ContentArrangement::Dynamic).set_width(44);
    table.set_header(vec!["job", "result", "took"]);
    for (name, code, ms) in jobs {
        let mut row = Row::new();
        row.add_cell(name.into());
        row.add_cell(Cell::new(if code == 0 { "ok".to_string() } else { format!("exit {code}") }));
        row.add_cell(Cell::new(format_duration(Duration::from_millis(ms))).set_alignment(CellAlignment::Right));
        table.add_row(row);
    }
    println!("{table}");
    let mut md = Table::new();
    md.load_preset(ASCII_MARKDOWN).set_header(["n", "square"]);
    for n in 1..=3 {
        md.add_row([n.to_string(), (n * n).to_string()]);
    }
    println!("{md}");
    println!("{} rows, {:?}", md.row_count(), md.column_iter().count());
    for s in ["2h 37min", "1year 2months", "15 ms 3us", "5", "3 lightyears", ""] {
        match parse_duration(s) {
            Ok(d) => println!("{s:?} = {d:?}"),
            Err(e) => println!("{s:?}: {e}"),
        }
    }
    let t = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    println!("{}", format_rfc3339_seconds(t));
    println!("{:?} {}", parse_rfc3339("2023-11-14T22:13:20Z").map(|x| x == t), parse_rfc3339("2023-13-01T00:00:00Z").unwrap_err());
}
