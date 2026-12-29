// A tokenizer, a parser with boxes and an interpreter: enums, matches, and calls through traits.
#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(i64),
    Op(char),
    Open,
    Close,
}

fn tokens(text: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(&c) = chars.peek() {
        match c {
            '0'..='9' => {
                let mut n = 0;
                while let Some(d) = chars.peek().and_then(|c| c.to_digit(10)) {
                    n = n * 10 + d as i64;
                    chars.next();
                }
                out.push(Token::Number(n));
                continue;
            }
            '(' => out.push(Token::Open),
            ')' => out.push(Token::Close),
            ' ' => {}
            c => out.push(Token::Op(c)),
        }
        chars.next();
    }
    out
}

enum Expr {
    Number(i64),
    Binary(char, Box<Expr>, Box<Expr>),
}

struct Parser<'a> {
    tokens: &'a [Token],
    at: usize,
}

impl Parser<'_> {
    fn expr(&mut self, level: usize) -> Result<Expr, String> {
        if level == 2 {
            let t = self.tokens.get(self.at).ok_or("too short")?;
            self.at += 1;
            return match t {
                Token::Number(n) => Ok(Expr::Number(*n)),
                Token::Open => {
                    let e = self.expr(0)?;
                    if self.tokens.get(self.at) != Some(&Token::Close) {
                        return Err(format!("no ) at {}", self.at));
                    }
                    self.at += 1;
                    Ok(e)
                }
                t => Err(format!("unexpected {t:?}")),
            };
        }
        let mut left = self.expr(level + 1)?;
        while let Some(Token::Op(op)) = self.tokens.get(self.at) {
            if !["+-", "*/"][level].contains(*op) {
                break;
            }
            self.at += 1;
            left = Expr::Binary(*op, Box::new(left), Box::new(self.expr(level + 1)?));
        }
        Ok(left)
    }
}

#[derive(Clone, Copy, Debug)]
enum Code {
    Push(i64),
    Add,
    Sub,
    Mul,
    Div,
}

fn compile(e: &Expr, out: &mut Vec<Code>) {
    match e {
        Expr::Number(n) => out.push(Code::Push(*n)),
        Expr::Binary(op, a, b) => {
            compile(a, out);
            compile(b, out);
            out.push(match op {
                '+' => Code::Add,
                '-' => Code::Sub,
                '*' => Code::Mul,
                _ => Code::Div,
            });
        }
    }
}

fn run(code: &[Code], stack: &mut Vec<i64>) -> Option<i64> {
    for c in code {
        if let Code::Push(n) = c {
            stack.push(*n);
            continue;
        }
        let b = stack.pop()?;
        let a = stack.pop()?;
        stack.push(match c {
            Code::Add => a.checked_add(b)?,
            Code::Sub => a - b,
            Code::Mul => a * b,
            Code::Div => a.checked_div(b)?,
            Code::Push(_) => unreachable!(),
        });
    }
    stack.pop()
}

trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> &str {
        "shape"
    }
}
struct Square(f64);
struct Circle(f64);
impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
    fn name(&self) -> &str {
        "square"
    }
}
impl Shape for Circle {
    fn area(&self) -> f64 {
        3.0 * self.0 * self.0
    }
}

fn main() {
    let text = "(1 + 2 * 3 - 4 / 2) * (17 - 5) + ".repeat(1000) + "1";
    let all = tokens(&text);
    let tree = Parser { tokens: &all, at: 0 }.expr(0).unwrap();
    let mut code = Vec::new();
    compile(&tree, &mut code);
    let mut stack = Vec::new();
    let mut sum = 0;
    for _ in 0..60 {
        sum += run(&code, &mut stack).unwrap();
    }
    println!("{} {} {sum}", all.len(), code.len());
    println!("{:?}", Parser { tokens: &tokens("1 + (2"), at: 0 }.expr(0).err());
    let shapes: Vec<Box<dyn Shape>> = (0..150_000).map(|i| if i % 3 == 0 { Box::new(Square(i as f64)) as Box<dyn Shape> } else { Box::new(Circle(1.0)) }).collect();
    println!("{} {}", shapes.iter().map(|s| s.area()).sum::<f64>(), shapes.iter().filter(|s| s.name() == "square").count());
}
