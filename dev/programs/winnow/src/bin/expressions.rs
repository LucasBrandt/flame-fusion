//! Arithmetic with variables, parsed and evaluated.
use std::collections::HashMap;
use winnow::ascii::{alpha1, digit1, float, multispace0};
use winnow::combinator::{alt, cut_err, delimited, eof, preceded, repeat, separated, terminated};
use winnow::error::{ContextError, StrContext, StrContextValue};
use winnow::prelude::*;
use winnow::token::one_of;

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Num(f64),
    Var(String),
    Call(String, Vec<Expr>),
    Bin(Box<Expr>, char, Box<Expr>),
}

fn token<'a, O, P: ModalParser<&'a str, O, ContextError>>(p: P) -> impl ModalParser<&'a str, O, ContextError> {
    delimited(multispace0, p, multispace0)
}
fn atom(input: &mut &str) -> ModalResult<Expr> {
    token(alt((
        float.map(Expr::Num),
        (alpha1, preceded('(', cut_err(terminated(separated(0.., expr, ','), ')')))).map(|(name, args): (&str, Vec<Expr>)| Expr::Call(name.into(), args)),
        alpha1.map(|v: &str| Expr::Var(v.to_string())),
        delimited('(', expr, cut_err(')').context(StrContext::Expected(StrContextValue::CharLiteral(')')))),
    )))
    .context(StrContext::Label("operand"))
    .parse_next(input)
}
fn level<'a>(ops: &'static [char], mut next: impl FnMut(&mut &'a str) -> ModalResult<Expr>) -> impl FnMut(&mut &'a str) -> ModalResult<Expr> {
    move |input| {
        let first = next(input)?;
        let rest: Vec<(char, Expr)> = repeat(0.., (one_of(ops), |i: &mut &'a str| next(i))).parse_next(input)?;
        Ok(rest.into_iter().fold(first, |a, (op, b)| Expr::Bin(Box::new(a), op, Box::new(b))))
    }
}
fn expr(input: &mut &str) -> ModalResult<Expr> {
    level(&['+', '-'], level(&['*', '/'], atom)).parse_next(input)
}
fn eval(e: &Expr, vars: &HashMap<&str, f64>) -> Result<f64, String> {
    Ok(match e {
        Expr::Num(n) => *n,
        Expr::Var(v) => *vars.get(v.as_str()).ok_or_else(|| format!("no {v}"))?,
        Expr::Call(f, args) => {
            let args = args.iter().map(|a| eval(a, vars)).collect::<Result<Vec<_>, _>>()?;
            match (f.as_str(), args.as_slice()) {
                ("max", [a, rest @ ..]) => rest.iter().fold(*a, |m, x| m.max(*x)),
                ("sqrt", [x]) => x.sqrt(),
                _ => return Err(format!("cannot call {f} with {} arguments", args.len())),
            }
        }
        Expr::Bin(a, op, b) => {
            let (a, b) = (eval(a, vars)?, eval(b, vars)?);
            match op { '+' => a + b, '-' => a - b, '*' => a * b, _ => a / b }
        }
    })
}
fn number(input: &mut &str) -> ModalResult<u32> {
    digit1.try_map(str::parse).parse_next(input)
}

fn main() {
    let vars = HashMap::from([("x", 3.0), ("pi", 3.14)]);
    for src in ["1 + 2 * x", "(1+2)*3 - 4/8", "max(1, x*2, sqrt(16)) * pi", "y + 1", "sqrt(1, 2)", "2 * (3 + 4", "1 + ", ""] {
        match (|i: &mut &str| terminated(expr, eof).parse_next(i)).parse(src) {
            Ok(e) => println!("{src} = {:?}", eval(&e, &vars)),
            Err(e) => println!("{src:?} fails at {}: {:?}", e.offset(), e.to_string()),
        }
    }
    println!("{:?}", expr.parse("a-1"));
    println!("{:?} {:?}", number.parse_peek("42 rest"), number.parse_peek("99999999999").is_err());
}
