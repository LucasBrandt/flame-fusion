//! An expression evaluator where every function returns anyhow::Result.
use anyhow::{bail, ensure, Context, Result};
use std::iter::Peekable;
use std::str::CharIndices;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Token {
    Num(f64),
    Op(char),
    Open,
    Close,
}

fn lex_number(input: &str, start: usize, chars: &mut Peekable<CharIndices>) -> Result<f64> {
    let mut end = start;
    while let Some(&(i, c)) = chars.peek() {
        if !c.is_ascii_digit() && c != '.' {
            break;
        }
        end = i + c.len_utf8();
        chars.next();
    }
    let text = &input[start..end];
    text.parse().with_context(|| format!("bad number {text:?} at offset {start}"))
}

fn lex(input: &str) -> Result<Vec<(usize, Token)>> {
    let mut chars = input.char_indices().peekable();
    let mut out = vec![];
    while let Some(&(pos, c)) = chars.peek() {
        let token = match c {
            ' ' => {
                chars.next();
                continue;
            }
            '0'..='9' | '.' => {
                out.push((pos, Token::Num(lex_number(input, pos, &mut chars)?)));
                continue;
            }
            '+' | '-' | '*' | '/' | '^' => Token::Op(c),
            '(' => Token::Open,
            ')' => Token::Close,
            other => bail!("unexpected character {other:?} at offset {pos}"),
        };
        out.push((pos, token));
        chars.next();
    }
    ensure!(!out.is_empty(), "nothing to evaluate");
    Ok(out)
}

struct Parser<'t> {
    tokens: &'t [(usize, Token)],
}

impl Parser<'_> {
    fn next(&mut self) -> Option<(usize, Token)> {
        let (first, rest) = self.tokens.split_first()?;
        self.tokens = rest;
        Some(*first)
    }

    fn expr(&mut self, min_power: u8) -> Result<f64> {
        let mut left = match self.next().context("unexpected end of input")? {
            (_, Token::Num(n)) => n,
            (_, Token::Op('-')) => -self.expr(5).context("in negation")?,
            (pos, Token::Open) => {
                let inner = self.expr(0).with_context(|| format!("in group opened at {pos}"))?;
                match self.next() {
                    Some((_, Token::Close)) => inner,
                    Some((at, t)) => bail!("expected `)` at offset {at}, found {t:?}"),
                    None => bail!("group opened at {pos} is never closed"),
                }
            }
            (pos, token) => bail!("unexpected {token:?} at offset {pos}"),
        };
        while let Some(&(pos, Token::Op(op))) = self.tokens.first() {
            let power = match op { '+' | '-' => 1, '*' | '/' => 3, _ => 7 };
            if power < min_power {
                break;
            }
            self.next();
            let right = self.expr(if op == '^' { power } else { power + 1 })?;
            left = match op {
                '+' => left + right, '-' => left - right, '*' => left * right, '^' => left.powf(right),
                _ if right == 0.0 => bail!("division by zero at offset {pos}"),
                _ => left / right,
            };
        }
        Ok(left)
    }
}

fn eval(input: &str) -> Result<f64> {
    let tokens = lex(input).context("lexing failed")?;
    let mut parser = Parser { tokens: &tokens };
    let value = parser.expr(0).with_context(|| format!("evaluating `{input}`"))?;
    ensure!(parser.tokens.is_empty(), "{} trailing token(s) in `{input}`", parser.tokens.len());
    Ok(value)
}

fn main() -> Result<()> {
    for input in ["1 + 2 * 3", "2 ^ 3 ^ 2", "-(4 - 6) * 0.5", "8 / 4 / 2", "", "1 + $", "1.2.3 + 1", "2 * (3 + (4 / 0))",
        "(1 + 2", "1 2", "3 + * 4", "-", ")"] {
        println!("{input:<20} {}", eval(input).map_or_else(|e| format!("error: {e:#}"), |v| v.to_string()));
    }
    let sum = ["1", "2 * 2", "10 - 1"].into_iter().map(eval).sum::<Result<f64>>()?;
    println!("sum {sum}");
    eval("(1 + (2 / (3 - 3)))").context("final expression").map(|v| println!("{v}"))
}
