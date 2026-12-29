// Strings: characters, slices, numbers in and out, and building longer ones.
use std::fmt::Write;

fn is_palindrome(s: &str) -> bool {
    let letters: Vec<char> = s.chars().filter(|c| c.is_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect();
    letters.iter().eq(letters.iter().rev())
}

fn caesar(s: &str, by: u8) -> String {
    s.chars()
        .map(|c| match c {
            'a'..='z' => ((c as u8 - b'a' + by) % 26 + b'a') as char,
            'A'..='Z' => ((c as u8 - b'A' + by) % 26 + b'A') as char,
            _ => c,
        })
        .collect()
}

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut before = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let cost = before + (x != *y) as usize;
            before = row[j + 1];
            row[j + 1] = cost.min(row[j] + 1).min(before + 1);
        }
    }
    row[b.len()]
}

fn main() {
    let text = "A man, a plan, a canal: Panama! Größe und Maß. ".repeat(600);
    println!("{} {}", is_palindrome("A man, a plan, a canal: Panama"), is_palindrome(&text));
    let coded = caesar(&text, 3);
    println!("{} {}", &coded[..40], caesar(&coded, 23) == text);
    println!("{}", distance(&text[..700], &coded[..700]));
    let mut csv = String::new();
    for i in 0..15_000 {
        writeln!(csv, "{i},{:.2},name{}", i as f64 / 7.0, i % 10).unwrap();
    }
    let (mut whole, mut real, mut named) = (0, 0.0, 0);
    for line in csv.lines() {
        let mut fields = line.split(',');
        whole += fields.next().unwrap().parse::<i32>().unwrap();
        real += fields.next().unwrap().parse::<f64>().unwrap();
        named += fields.next().filter(|n| n.ends_with('7')).map_or(0, str::len);
    }
    println!("{} {whole} {real:.2} {named}", csv.len());
    let mut s = String::new();
    for (i, c) in text.char_indices() {
        if i % 2 == 0 {
            s.push(c);
        } else {
            s.push_str("-");
        }
    }
    println!("{} {}", s.len(), s.matches('a').count());
}
