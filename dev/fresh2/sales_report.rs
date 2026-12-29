// Reads CSV on stdin, validates it and prints grouped summaries.
use std::collections::btree_map::Entry;
use std::collections::BTreeMap;
use std::error::Error;
use std::io::{self, BufRead, Read};

#[derive(Debug)]
struct Csv<R> {
    reader: R,
    line: usize,
    delimiter: char,
}

#[derive(Debug, PartialEq)]
struct Record {
    line: usize,
    fields: Vec<String>,
}

impl<R: BufRead> Csv<R> {
    fn new(reader: R) -> Self {
        Csv { reader, line: 0, delimiter: ',' }
    }
}

impl<R: BufRead> Iterator for Csv<R> {
    type Item = Result<Record, Box<dyn Error>>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut raw = String::new();
        let start = self.line + 1;
        // a record goes on while a quote is open
        loop {
            match self.reader.read_line(&mut raw) {
                Ok(0) if raw.is_empty() => return None,
                Ok(0) => return Some(Err(format!("line {start}: quote never closed").into())),
                Ok(_) => self.line += 1,
                Err(e) => return Some(Err(e.into())),
            }
            if raw.matches('"').count() % 2 == 0 {
                break;
            }
        }
        let text = raw.trim_end_matches(&['\r', '\n'][..]);
        let mut fields = vec![];
        let mut field = String::new();
        let mut quoted = false;
        let mut it = text.chars().peekable();
        while let Some(c) = it.next() {
            match c {
                '"' if quoted && it.peek() == Some(&'"') => {
                    field.push('"');
                    it.next();
                }
                '"' => quoted = !quoted,
                c if c == self.delimiter && !quoted => fields.push(std::mem::take(&mut field)),
                c => field.push(c),
            }
        }
        fields.push(field);
        Some(Ok(Record { line: start, fields }))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Region {
    North,
    South,
    East,
    West,
}

impl TryFrom<&str> for Region {
    type Error = String;
    fn try_from(s: &str) -> Result<Self, String> {
        Ok(match s.to_ascii_lowercase().as_str() {
            "n" | "north" => Region::North,
            "s" | "south" => Region::South,
            "e" | "east" => Region::East,
            "w" | "west" => Region::West,
            other => return Err(format!("unknown region '{other}'")),
        })
    }
}

#[derive(Debug, Clone)]
struct Sale {
    month: u8,
    region: Region,
    product: String,
    units: u32,
    price: f64,
    note: Option<String>,
}

fn parse_sale(columns: &BTreeMap<String, usize>, r: &Record) -> Result<Sale, String> {
    let get = |name: &str| -> Result<&str, String> {
        let i = columns.get(name).ok_or(format!("no column {name}"))?;
        r.fields.get(*i).map(|s| s.trim()).ok_or_else(|| format!("only {} fields", r.fields.len()))
    };
    let context = |what: &'static str| move |e: &dyn std::fmt::Display| format!("{what}: {e}");
    let date = get("date")?;
    let month = match date.split('-').collect::<Vec<_>>()[..] {
        [y, m, _] if y.len() == 4 => m.parse::<u8>().map_err(|e| context("month")(&e))?,
        _ => return Err(format!("bad date {date:?}")),
    };
    Ok(Sale {
        month,
        region: get("region")?.try_into()?,
        product: get("product")?.to_string(),
        units: get("units")?.parse().map_err(|e| context("units")(&e))?,
        price: get("price")?.trim_start_matches('$').parse().map_err(|e| context("price")(&e))?,
        note: Some(get("note")?).filter(|n| !n.is_empty()).map(str::to_owned),
    })
}

#[derive(Default, Clone, Copy, Debug)]
struct Totals {
    count: usize,
    units: u32,
    revenue: f64,
    max: f64,
}

impl std::ops::AddAssign<&Sale> for Totals {
    fn add_assign(&mut self, s: &Sale) {
        let amount = s.units as f64 * s.price;
        self.count += 1;
        self.units += s.units;
        self.revenue += amount;
        self.max = self.max.max(amount);
    }
}

impl<'a> FromIterator<&'a Sale> for Totals {
    fn from_iter<T: IntoIterator<Item = &'a Sale>>(iter: T) -> Self {
        iter.into_iter().fold(Self::default(), |mut t, s| {
            t += s;
            t
        })
    }
}

fn group_by<'a, K: Ord, F: Fn(&Sale) -> K>(sales: &'a [Sale], key: F) -> BTreeMap<K, Vec<&'a Sale>> {
    let mut map = BTreeMap::new();
    for s in sales {
        match map.entry(key(s)) {
            Entry::Vacant(v) => {
                v.insert(vec![s]);
            }
            Entry::Occupied(mut o) => o.get_mut().push(s),
        }
    }
    map
}

fn thousands(x: f64) -> String {
    let s = format!("{x:.2}");
    let (int, frac) = s.split_once('.').unwrap();
    let grouped = int
        .as_bytes()
        .rchunks(3)
        .rev()
        .map(|c| std::str::from_utf8(c).unwrap())
        .collect::<Vec<_>>()
        .join(",");
    grouped + "." + frac
}

fn median(values: &mut Vec<f64>) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mid = values.len() / 2;
    let (_, m, _) = values.select_nth_unstable_by(mid, |a, b| a.partial_cmp(b).unwrap());
    let upper = *m;
    if values.len() % 2 == 1 {
        return Some(upper);
    }
    let lower = values[..mid].iter().copied().fold(f64::NEG_INFINITY, f64::max);
    Some((lower + upper) / 2.0)
}

fn pivot(sales: &[Sale]) {
    let months: Vec<u8> = group_by(sales, |s| s.month).into_keys().collect();
    print!("{:<8}", "");
    months.iter().for_each(|m| print!("{:>12}", format!("m{m:02}")));
    println!("{:>12}", "total");
    for (region, list) in group_by(sales, |s| s.region) {
        let name = format!("{region:?}");
        print!("{name:<8}");
        for m in &months {
            let t: Totals = list.iter().copied().filter(|s| s.month == *m).collect();
            if t.count == 0 { print!("{:>12}", "-") } else { print!("{:>12}", thousands(t.revenue)) }
        }
        println!("{:>12}", thousands(list.into_iter().collect::<Totals>().revenue));
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let stdin = io::stdin().lock();
    let mut csv = Csv::new(stdin);
    let header = csv.next().ok_or("empty input")??;
    let columns: BTreeMap<String, usize> =
        header.fields.iter().enumerate().map(|(i, f)| (f.trim().to_lowercase(), i)).collect();
    println!("columns {:?}", columns.keys().collect::<Vec<_>>());

    let mut sales = Vec::new();
    let mut problems = Vec::new();
    for r in csv.by_ref() {
        let r = match r {
            Ok(r) => r,
            Err(e) => {
                problems.push((0, e.to_string()));
                break;
            }
        };
        if r.fields.iter().all(|f| f.is_empty()) {
            continue;
        }
        match parse_sale(&columns, &r) {
            Ok(s) => sales.push(s),
            Err(e) => problems.push((r.line, e)),
        }
    }
    println!("{} sales, {} problems, {} lines", sales.len(), problems.len(), csv.line);
    for (line, p) in &problems {
        println!("  {line:>3}: {p}");
    }

    println!();
    pivot(&sales);
    println!();
    let mut products: Vec<(String, Totals)> =
        group_by(&sales, |s| s.product.clone()).into_iter().map(|(k, v)| (k, v.into_iter().collect())).collect();
    products.sort_by(|(an, a), (bn, b)| b.revenue.total_cmp(&a.revenue).then_with(|| an.cmp(bn)));
    let total: Totals = sales.iter().collect();
    let width = products.iter().map(|p| p.0.chars().count()).max().unwrap_or(0);
    let mut running = 0.0;
    for (name, t) in &products {
        running += t.revenue;
        println!(
            "{name:<width$} {:>3} x {:>6} units {:>12} {:>5.1}% {:>6.1}% {}",
            t.count,
            t.units,
            thousands(t.revenue),
            t.revenue / total.revenue * 100.0,
            100.0 * running / total.revenue,
            "*".repeat((t.revenue / total.revenue * 40.0).round() as usize)
        );
    }
    let mut amounts: Vec<f64> = sales.iter().map(|s| s.units as f64 * s.price).collect();
    println!("median {:?}, max {}, all {}", median(&mut amounts), total.max, thousands(total.revenue));
    println!("median of none {:?}", median(&mut vec![]));

    let best = sales.iter().max_by(|a, b| a.price.partial_cmp(&b.price).unwrap()).ok_or("no sales")?;
    println!("{best:#?}");
    for s in sales.iter().filter_map(|s| s.note.as_deref()) {
        println!("note: {}", s.replace('\n', " / "));
    }
    let mut rest = String::new();
    csv.reader.read_to_string(&mut rest)?;
    println!("unread {:?}", rest);
    if !problems.is_empty() {
        return Err(format!("{} bad lines, first: {}", problems.len(), problems[0].1).into());
    }
    Ok(())
}
