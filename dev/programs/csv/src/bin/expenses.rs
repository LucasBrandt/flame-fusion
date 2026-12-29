//! Reads a small expense report and writes a summary per category.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::error::Error;

const DATA: &str = "\
date,category,amount,note
2024-01-03,food,12.50,lunch
2024-01-04,travel,230.00,\"train, second class\"
2024-01-04,food,8.20,
2024-01-09,office,49.99,\"a \"\"good\"\" keyboard\"
2024-01-11,travel,17.35,taxi
";

#[derive(Debug, Deserialize)]
struct Expense {
    date: String,
    category: String,
    amount: f64,
    note: Option<String>,
}

#[derive(Serialize)]
struct Summary<'a> {
    category: &'a str,
    count: usize,
    total: f64,
    largest: f64,
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut reader = csv::Reader::from_reader(DATA.as_bytes());
    println!("headers: {:?}", reader.headers()?);
    let expenses = reader.deserialize().collect::<Result<Vec<Expense>, _>>()?;
    for e in &expenses {
        println!("{} {:<8} {:>8.2} {}", e.date, e.category, e.amount, e.note.as_deref().unwrap_or("-"));
    }

    let mut groups: BTreeMap<&str, Vec<&Expense>> = BTreeMap::new();
    for e in &expenses {
        groups.entry(&e.category).or_default().push(e);
    }
    let mut writer = csv::Writer::from_writer(vec![]);
    for (category, list) in &groups {
        writer.serialize(Summary {
            category,
            count: list.len(),
            total: list.iter().map(|e| e.amount).sum(),
            largest: list.iter().map(|e| e.amount).fold(0.0, f64::max),
        })?;
    }
    print!("{}", String::from_utf8(writer.into_inner()?)?);

    let bad = "a,b\n1,2\n3\n";
    let mut reader = csv::ReaderBuilder::new().has_headers(true).from_reader(bad.as_bytes());
    for row in reader.records() {
        match row {
            Ok(r) => println!("row {:?} at line {}", r.iter().collect::<Vec<_>>(), r.position().unwrap().line()),
            Err(e) => println!("error: {e}"),
        }
    }
    Ok(())
}
