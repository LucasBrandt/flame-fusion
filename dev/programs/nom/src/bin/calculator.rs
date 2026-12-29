//! Arithmetic expressions: parse to an AST with precedence, then evaluate.
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{alpha1, char, multispace0, one_of};
use nom::combinator::{all_consuming, cut, map, opt, recognize};
use nom::error::{context, ParseError};
use nom::multi::{fold, separated_list0};
use nom::number::complete::double;
use nom::sequence::{delimited, pair, preceded, terminated};
use nom::{Finish, IResult, Parser};
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Num(f64),
    Var(String),
    Neg(Box<Expr>),
    Bin(Box<Expr>, char, Box<Expr>),
    Call(String, Vec<Expr>),
}
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Num(n) => write!(f, "{n}"),
            Expr::Var(v) => f.write_str(v),
            Expr::Neg(e) => write!(f, "(-{e})"),
            Expr::Bin(a, op, b) => write!(f, "({a} {op} {b})"),
            Expr::Call(name, args) => {
                write!(f, "{name}(")?;
                for (i, a) in args.iter().enumerate() {
                    write!(f, "{}{a}", if i > 0 { ", " } else { "" })?;
                }
                f.write_str(")")
            }
        }
    }
}

fn ws<'a, O, E: ParseError<&'a str>, F: Parser<&'a str, Output = O, Error = E>>(inner: F) -> impl Parser<&'a str, Output = O, Error = E> {
    delimited(multispace0, inner, multispace0)
}

fn atom(i: &str) -> IResult<&str, Expr> {
    let args = delimited(char('('), separated_list0(char(','), expr), cut(char(')')));
    ws(alt((
        map(double, Expr::Num),
        map(pair(alpha1, args), |(name, args): (&str, _)| Expr::Call(name.into(), args)),
        map(recognize(pair(alpha1, opt(tag("'")))), |v: &str| Expr::Var(v.into())),
        delimited(char('('), expr, context("closing paren", cut(char(')')))),
        map(preceded(char('-'), atom), |e| Expr::Neg(Box::new(e))),
    )))
    .parse(i)
}

fn power(i: &str) -> IResult<&str, Expr> {
    let (i, base) = atom(i)?;
    match opt(preceded(char('^'), cut(power))).parse(i)? {
        (i, Some(exp)) => Ok((i, Expr::Bin(base.into(), '^', exp.into()))),
        (i, None) => Ok((i, base)),
    }
}

fn left_assoc<'a>(ops: &'static str, mut next: impl FnMut(&'a str) -> IResult<&'a str, Expr>) -> impl FnMut(&'a str) -> IResult<&'a str, Expr> {
    move |i| {
        let (i, first) = next(i)?;
        fold(0.., pair(one_of(ops), cut(&mut next)), move || first.clone(), |a, (op, b)| Expr::Bin(a.into(), op, b.into())).parse(i)
    }
}

fn expr(i: &str) -> IResult<&str, Expr> {
    left_assoc("+-", left_assoc("*/%", power))(i)
}

fn eval(e: &Expr, vars: &[(&str, f64)]) -> Result<f64, String> {
    Ok(match e {
        Expr::Num(n) => *n,
        Expr::Var(v) => vars.iter().find(|(k, _)| k == v).map(|p| p.1).ok_or(format!("unknown variable {v}"))?,
        Expr::Neg(e) => -eval(e, vars)?,
        Expr::Bin(a, op, b) => match (eval(a, vars)?, op, eval(b, vars)?) {
            (_, '/' | '%', 0.0) => return Err(format!("division by zero in {e}")),
            (a, '+', b) => a + b,
            (a, '-', b) => a - b,
            (a, '*', b) => a * b,
            (a, '/', b) => a / b,
            (a, '%', b) => a % b,
            (a, _, b) => a.powf(b),
        },
        Expr::Call(name, args) => {
            let args = args.iter().map(|a| eval(a, vars)).collect::<Result<Vec<_>, _>>()?;
            match (name.as_str(), &args[..]) {
                ("sqrt", [x]) => x.sqrt(),
                ("max", [_, ..]) => args.iter().copied().fold(f64::MIN, f64::max),
                (_, args) => return Err(format!("no function {name}/{}", args.len())),
            }
        }
    })
}

fn main() {
    let vars = [("x", 3.0), ("pi", 3.14159)];
    for src in [
        "1 + 2 * 3", "(1+2) * 3", "2 ^ 3 ^ 2", "10 - 4 - 3", "-x ^ 2", " 7 % 4 / 2 ", "sqrt(16) + max(1, x, 2.5e0)", "2 * pi * x",
        "1 / (x - 3)", "y + 1", "sin(1)", "f(", "1 +", "(1 + 2", "2 $ 3", "", "1e400",
    ] {
        match terminated(all_consuming(expr), multispace0).parse(src).finish() {
            Ok((_, e)) => println!("{src:<28} {e} = {}", eval(&e, &vars).map_or_else(|m| m, |v| v.to_string())),
            Err(e) => println!("{src:<28} error at {:?}: {:?}", e.input, e.code),
        }
    }
    println!("{:#?}", expr("a - 1.5 rest"));
}
