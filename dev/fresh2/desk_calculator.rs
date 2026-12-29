//! A dc-like desk calculator reading stdin; the exit code tells how many lines failed.

use std::collections::HashMap;
use std::io::{self, BufRead, IsTerminal, Write};
use std::process;

#[derive(Debug, Clone, PartialEq)]
enum Item {
    Num(i128),
    Str(String),
}

#[derive(Debug)]
enum CalcError {
    Empty { op: char, need: usize, have: usize },
    Type { op: char, found: &'static str },
    DivZero,
    Overflow(char),
    Unknown(char),
    Unclosed,
    TooDeep,
    Quit(i32),
}

impl std::fmt::Display for CalcError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match *self {
            CalcError::Empty { op, need, have } => {
                write!(f, "'{op}' needs {need} value{}, stack has {have}", if need == 1 { "" } else { "s" })
            }
            CalcError::Type { op, found } => write!(f, "'{op}' cannot be used on a {found}"),
            CalcError::DivZero => write!(f, "divide by zero"),
            CalcError::Overflow(op) => write!(f, "'{op}' overflows"),
            CalcError::Unknown(c) if c.is_control() => write!(f, "{:#04x} unimplemented", c as u32),
            CalcError::Unknown(c) => write!(f, "'{}' ({:#o}) unimplemented", c, c as u32),
            CalcError::Unclosed => write!(f, "unbalanced '['"),
            CalcError::TooDeep => f.write_str("macros nested too deeply"),
            CalcError::Quit(_) => Ok(()),
        }
    }
}

struct Calc<W: Write> {
    stack: Vec<Item>,
    registers: HashMap<char, Vec<Item>>,
    base_in: u32,
    base_out: u32,
    out: W,
    ops: u64,
}

impl<W: Write> Calc<W> {
    fn new(out: W) -> Self {
        Calc { stack: vec![], registers: HashMap::new(), base_in: 10, base_out: 10, out, ops: 0 }
    }

    fn need(&self, op: char, need: usize) -> Result<(), CalcError> {
        let have = self.stack.len();
        if have < need { Err(CalcError::Empty { op, need, have }) } else { Ok(()) }
    }

    fn numbers<const N: usize>(&mut self, op: char) -> Result<[i128; N], CalcError> {
        self.need(op, N)?;
        let mut out = [0; N];
        for (slot, item) in out.iter_mut().zip(&self.stack[self.stack.len() - N..]) {
            match item {
                Item::Num(n) => *slot = *n,
                Item::Str(_) => return Err(CalcError::Type { op, found: "string" }),
            }
        }
        self.stack.truncate(self.stack.len() - N);
        Ok(out)
    }

    fn format(&self, n: i128) -> String {
        if self.base_out == 10 {
            return n.to_string();
        }
        let mut digits = Vec::new();
        let mut m = n.unsigned_abs();
        while m > 0 || digits.is_empty() {
            digits.push(char::from_digit((m % self.base_out as u128) as u32, self.base_out).unwrap().to_ascii_uppercase());
            m /= self.base_out as u128;
        }
        if n < 0 {
            digits.push('-');
        }
        digits.iter().rev().collect()
    }

    fn show(&self, item: &Item) -> String {
        match item {
            Item::Num(n) => self.format(*n),
            Item::Str(s) => s.clone(),
        }
    }

    fn eval(&mut self, src: &str, depth: usize) -> Result<(), CalcError> {
        if depth > 50 {
            return Err(CalcError::TooDeep);
        }
        let mut chars = src.chars().peekable();
        while let Some(c) = chars.next() {
            self.ops += 1;
            match c {
                ' ' | '\t' => {}
                '#' => break,
                '0'..='9' | 'A'..='F' | '_' => {
                    let mut value: i128 = if c == '_' { 0 } else { c.to_digit(16).unwrap() as i128 };
                    while let Some(d) = chars.peek().and_then(|d| if d.is_lowercase() { None } else { d.to_digit(16) }) {
                        value = value
                            .checked_mul(self.base_in as i128)
                            .and_then(|v| v.checked_add(d as i128))
                            .ok_or(CalcError::Overflow('0'))?;
                        chars.next();
                    }
                    self.stack.push(Item::Num(if c == '_' { -value } else { value }));
                }
                '[' => {
                    let mut level = 1;
                    let mut s = String::new();
                    for c in chars.by_ref() {
                        level += match c { '[' => 1, ']' => -1, _ => 0 };
                        if level == 0 {
                            break;
                        }
                        s.push(c);
                    }
                    if level > 0 {
                        return Err(CalcError::Unclosed);
                    }
                    self.stack.push(Item::Str(s));
                }
                '+' | '-' | '*' | '/' | '%' | '^' => {
                    let [a, b] = self.numbers(c)?;
                    let r = match c {
                        '+' => a.checked_add(b),
                        '-' => a.checked_sub(b),
                        '*' => a.checked_mul(b),
                        '/' | '%' if b == 0 => return Err(CalcError::DivZero),
                        '/' => a.checked_div(b),
                        '%' => a.checked_rem(b),
                        _ => u32::try_from(b).ok().and_then(|b| a.checked_pow(b)),
                    };
                    self.stack.push(Item::Num(r.ok_or(CalcError::Overflow(c))?));
                }
                '~' => {
                    let [a, b] = self.numbers(c)?;
                    if b == 0 {
                        return Err(CalcError::DivZero);
                    }
                    self.stack.extend([a / b, a % b].map(Item::Num));
                }
                'v' => {
                    let [a] = self.numbers(c)?;
                    if a < 0 {
                        return Err(CalcError::Type { op: c, found: "negative number" });
                    }
                    self.stack.push(Item::Num(a.isqrt()));
                }
                'p' | 'n' => {
                    self.need(c, 1)?;
                    let text = self.show(self.stack.last().unwrap());
                    if c == 'n' {
                        self.stack.pop();
                        write!(self.out, "{text}").unwrap();
                    } else {
                        writeln!(self.out, "{text}").unwrap();
                    }
                }
                'f' => {
                    for item in self.stack.iter().rev() {
                        writeln!(self.out, "{}", self.show(item)).unwrap();
                    }
                }
                'P' => {
                    self.need(c, 1)?;
                    match self.stack.pop() {
                        Some(Item::Str(s)) => write!(self.out, "{s}").unwrap(),
                        Some(Item::Num(n)) => write!(self.out, "{}", u8::try_from(n).map_or('?', char::from)).unwrap(),
                        None => unreachable!(),
                    }
                }
                'c' => self.stack.clear(),
                'd' => {
                    self.need(c, 1)?;
                    self.stack.extend_from_within(self.stack.len() - 1..);
                }
                'r' => {
                    self.need(c, 2)?;
                    let n = self.stack.len();
                    self.stack.swap(n - 1, n - 2);
                }
                'R' => {
                    let [n] = self.numbers(c)?;
                    let k = n.unsigned_abs() as usize;
                    self.need(c, k)?;
                    let from = self.stack.len() - k;
                    if k > 0 {
                        if n > 0 { self.stack[from..].rotate_left(1) } else { self.stack[from..].rotate_right(1) }
                    }
                }
                'z' => self.stack.push(Item::Num(self.stack.len() as i128)),
                'Z' => {
                    self.need(c, 1)?;
                    let top = self.stack.pop().unwrap();
                    let len = match &top { Item::Str(s) => s.chars().count(), Item::Num(n) => n.unsigned_abs().checked_ilog10().unwrap_or(0) as usize + 1 };
                    self.stack.push(Item::Num(len as i128));
                }
                'i' | 'o' => {
                    let [b] = self.numbers(c)?;
                    if !(2..=16).contains(&b) {
                        return Err(CalcError::Type { op: c, found: "number outside 2..16" });
                    }
                    *(if c == 'i' { &mut self.base_in } else { &mut self.base_out }) = b as u32;
                }
                's' | 'l' | 'S' | 'L' => {
                    let r = chars.next().ok_or(CalcError::Unclosed)?;
                    let slot = self.registers.entry(r).or_default();
                    if c.eq_ignore_ascii_case(&'s') {
                        let v = self.stack.pop().ok_or(CalcError::Empty { op: c, need: 1, have: 0 })?;
                        if c == 's' {
                            slot.pop();
                        }
                        slot.push(v);
                    } else {
                        let v = if c == 'l' { slot.last().cloned() } else { slot.pop() };
                        self.stack.push(v.unwrap_or(Item::Num(0)));
                    }
                }
                'x' => {
                    self.need(c, 1)?;
                    match self.stack.pop() {
                        Some(Item::Str(s)) => self.eval(&s, depth + 1)?,
                        Some(num) => self.stack.push(num),
                        None => {}
                    }
                }
                '<' | '>' | '=' | '!' => {
                    let mut op = c;
                    let negate = c == '!';
                    if negate {
                        op = chars.next().filter(|c| "<>=".contains(*c)).ok_or(CalcError::Unknown('!'))?;
                    }
                    let r = chars.next().ok_or(CalcError::Unclosed)?;
                    let [b, a] = self.numbers(op)?;
                    let holds = match op { '<' => a < b, '>' => a > b, _ => a == b };
                    if holds != negate {
                        match self.registers.get(&r).and_then(|v| v.last()).cloned() {
                            Some(Item::Str(s)) => self.eval(&s, depth + 1)?,
                            Some(n) => self.stack.push(n),
                            None => {}
                        }
                    }
                }
                'q' => {
                    let code = match self.stack.last() { Some(Item::Num(n)) => (*n & 0xff) as i32, _ => 0 };
                    return Err(CalcError::Quit(code));
                }
                other => return Err(CalcError::Unknown(other)),
            }
        }
        Ok(())
    }
}

fn main() {
    let stdin = io::stdin();
    if stdin.is_terminal() {
        eprintln!("reading from a terminal");
    }
    let mut calc = Calc::new(io::stdout().lock());
    let mut failed = 0;
    let mut lines = 0;
    for (no, line) in stdin.lock().lines().enumerate() {
        let line = match line {
            Ok(l) => l,
            Err(e) => {
                eprintln!("dc: line {}: {e}", no + 1);
                process::exit(74);
            }
        };
        lines += 1;
        match calc.eval(&line, 0) {
            Ok(()) => {}
            Err(CalcError::Quit(code)) => {
                calc.out.flush().unwrap();
                eprintln!("quit on line {} after {} operations", no + 1, calc.ops);
                process::exit(code + failed);
            }
            Err(e) => {
                failed += 1;
                calc.out.flush().unwrap();
                eprintln!("dc: line {}: {e}", no + 1);
            }
        }
    }
    println!("{lines} lines, {failed} failed, {} items left", calc.stack.len());
    process::exit(if failed > 0 { 1 } else { 0 });
}
