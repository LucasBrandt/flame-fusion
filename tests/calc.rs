use std::collections::HashMap;
use std::iter::Peekable;
use std::str::Chars;
#[derive(Debug, Clone, PartialEq)]
enum Token {
    Num(f64),
    Op(char),
    LParen,
    RParen,
    Ident(String),
}
struct Lexer<'a> {
    chars: Peekable<Chars<'a>>,
}
impl<'a> Lexer<'a> {
    fn new(s: &'a str) -> Self {
        Lexer {
            chars: s.chars().peekable(),
        }
    }
    fn tokens(mut self) -> Result<Vec<Token>, String> {
        let mut out = Vec::new();
        while let Some(&c) = self.chars.peek() {
            match c {
                ' ' => {
                    self.chars.next();
                }
                '0'..='9' | '.' => {
                    let mut s = String::new();
                    while let Some(&d) = self.chars.peek() {
                        if d.is_ascii_digit() || d == '.' {
                            s.push(d);
                            self.chars.next();
                        } else {
                            break;
                        }
                    }
                    out.push(Token::Num(s.parse().map_err(|e| format!("{:?}: {}", s, e))?));
                }
                '+' | '-' | '*' | '/' | '^' => {
                    out.push(Token::Op(c));
                    self.chars.next();
                }
                '(' => {
                    out.push(Token::LParen);
                    self.chars.next();
                }
                ')' => {
                    out.push(Token::RParen);
                    self.chars.next();
                }
                c if c.is_alphabetic() => {
                    let mut s = String::new();
                    while let Some(d) = self.chars.next_if(|x| x.is_alphanumeric()) {
                        s.push(d);
                    }
                    out.push(Token::Ident(s));
                }
                other => return Err(format!("unexpected {:?}", other)),
            }
        }
        Ok(out)
    }
}
struct Parser {
    toks: Vec<Token>,
    pos: usize,
    vars: HashMap<String, f64>,
}
impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.toks.get(self.pos)
    }
    fn next(&mut self) -> Option<Token> {
        let t = self.toks.get(self.pos).cloned();
        self.pos += 1;
        t
    }
    fn expr(&mut self, min: u8) -> Result<f64, String> {
        let mut lhs = match self.next() {
            Some(Token::Num(n)) => n,
            Some(Token::Ident(name)) => *self.vars.get(&name).ok_or(format!("unknown {name}"))?,
            Some(Token::Op('-')) => -self.expr(9)?,
            Some(Token::LParen) => {
                let v = self.expr(0)?;
                if self.next() != Some(Token::RParen) {
                    return Err("expected )".to_string());
                }
                v
            }
            t => return Err(format!("bad token {:?}", t)),
        };
        loop {
            let op = match self.peek() {
                Some(Token::Op(c)) => *c,
                _ => break,
            };
            let (l, r) = match op {
                '+' | '-' => (1, 2),
                '*' | '/' => (3, 4),
                '^' => (6, 5),
                _ => unreachable!(),
            };
            if l < min {
                break;
            }
            self.next();
            let rhs = self.expr(r)?;
            lhs = match op {
                '+' => lhs + rhs,
                '-' => lhs - rhs,
                '*' => lhs * rhs,
                '/' => {
                    if rhs == 0.0 {
                        return Err("div by zero".into());
                    }
                    lhs / rhs
                }
                '^' => lhs.powf(rhs),
                _ => unreachable!(),
            };
        }
        Ok(lhs)
    }
}
fn eval(s: &str) -> Result<f64, String> {
    let toks = Lexer::new(s).tokens()?;
    let mut vars = HashMap::new();
    vars.insert("pi".to_string(), 3.14);
    let mut p = Parser { toks, pos: 0, vars };
    let v = p.expr(0)?;
    if p.pos < p.toks.len() {
        return Err(format!("trailing {:?}", p.toks[p.pos]));
    }
    Ok(v)
}
fn main() {
    for s in [
        "1 + 2 * 3",
        "(1+2)*3 - 4/2",
        "2^3^2",
        "-2^2",
        "pi * 2",
        "1/0",
        "1 $ 2",
        "1.2.3",
        "(1",
        "x",
        "1 2",
    ] {
        println!("{s} => {:?}", eval(s));
    }
}
