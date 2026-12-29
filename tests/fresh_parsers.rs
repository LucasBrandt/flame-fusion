use std::collections::BTreeMap;
use std::fmt::Debug;
use std::marker::PhantomData;

type ParseResult<'a, T> = Result<(T, &'a str), Failure<'a>>;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Failure<'a> {
    expected: &'static str,
    rest: &'a str,
}

trait Parser<'a, T>: Sized {
    fn parse(&self, input: &'a str) -> ParseResult<'a, T>;

    fn map<U, F: Fn(T) -> U>(self, f: F) -> Map<Self, F, T> {
        Map { inner: self, f, _t: PhantomData }
    }
    fn then<U, P: Parser<'a, U>>(self, next: P) -> impl Parser<'a, (T, U)> {
        move |input| {
            let (a, rest) = self.parse(input)?;
            let (b, rest) = next.parse(rest)?;
            Ok(((a, b), rest))
        }
    }
    fn or<P: Parser<'a, T>>(self, other: P) -> impl Parser<'a, T> {
        move |input: &'a str| match self.parse(input) {
            Err(first) => other.parse(input).map_err(|second| if first.rest.len() < second.rest.len() { first } else { second }),
            ok => ok,
        }
    }
    fn many(self) -> Many<Self> {
        Many { inner: self, min: 0 }
    }
    fn separated<S, P: Parser<'a, S>>(self, sep: P) -> impl Parser<'a, Vec<T>> {
        move |input: &'a str| {
            let mut out = vec![];
            let mut rest = input;
            loop {
                match self.parse(rest) {
                    Ok((x, r)) => {
                        out.push(x);
                        rest = r;
                    }
                    Err(e) if e.rest.len() == input.len() => return Ok((out, input)),
                    Err(e) => return Err(e),
                }
                match sep.parse(rest) {
                    Ok((_, r)) => rest = r,
                    Err(_) => return Ok((out, rest)),
                }
            }
        }
    }
    fn dyned(self) -> Box<dyn Fn(&'a str) -> ParseResult<'a, T> + 'a>
    where
        Self: 'a,
    {
        Box::new(move |i| self.parse(i))
    }
}

impl<'a, T, F> Parser<'a, T> for F
where
    F: Fn(&'a str) -> ParseResult<'a, T>,
{
    fn parse(&self, input: &'a str) -> ParseResult<'a, T> {
        self(input)
    }
}

struct Map<P, F, T> {
    inner: P,
    f: F,
    _t: PhantomData<fn(T)>,
}
impl<'a, T, U, P: Parser<'a, T>, F: Fn(T) -> U> Parser<'a, U> for Map<P, F, T> {
    fn parse(&self, input: &'a str) -> ParseResult<'a, U> {
        self.inner.parse(input).map(|(t, rest)| ((self.f)(t), rest))
    }
}

struct Many<P> {
    inner: P,
    min: usize,
}
impl<P> Many<P> {
    fn at_least(self, min: usize) -> Self {
        Many { min, ..self }
    }
}
impl<'a, T, P: Parser<'a, T>> Parser<'a, Vec<T>> for Many<P> {
    fn parse(&self, mut input: &'a str) -> ParseResult<'a, Vec<T>> {
        let mut out = Vec::new();
        loop {
            match self.inner.parse(input) {
                Ok((x, rest)) => {
                    out.push(x);
                    input = rest;
                }
                Err(e) if out.len() < self.min => return Err(e),
                Err(_) => return Ok((out, input)),
            }
        }
    }
}

fn lit<'a>(what: &'static str) -> impl Parser<'a, &'a str> + Clone {
    move |input: &'a str| match input.strip_prefix(what) {
        Some(rest) => Ok((&input[..what.len()], rest)),
        None => Err(Failure { expected: what, rest: input }),
    }
}

fn span<'a>(expected: &'static str, pred: impl Fn(char) -> bool) -> impl Parser<'a, &'a str> {
    move |input: &'a str| {
        let end = input.char_indices().find(|&(_, c)| !pred(c)).map_or(input.len(), |(i, _)| i);
        if end == 0 { Err(Failure { expected, rest: input }) } else { Ok((&input[..end], &input[end..])) }
    }
}

fn spaces(input: &str) -> ParseResult<'_, ()> {
    Ok(((), input.trim_start()))
}

fn token<'a, T>(p: impl Parser<'a, T>) -> impl Parser<'a, T> {
    p.then(spaces).map(|(t, ())| t)
}

#[derive(Debug, Clone, PartialEq)]
enum Query<'a> {
    Term { field: Option<&'a str>, word: &'a str },
    Range(&'a str, std::ops::Range<u32>),
    All(Vec<Query<'a>>),
    Any(Vec<Query<'a>>),
    Not(Box<Query<'a>>),
}

fn word<'a>() -> impl Parser<'a, &'a str> {
    span("a word", |c| c.is_alphanumeric())
}

fn number(input: &str) -> ParseResult<'_, u32> {
    let (digits, rest) = span("a number", |c| c.is_ascii_digit()).parse(input)?;
    digits.parse().map(|n| (n, rest)).map_err(|_| Failure { expected: "a smaller number", rest: input })
}

fn atom(input: &str) -> ParseResult<'_, Query<'_>> {
    let negated = token(lit("!")).then(atom).map(|(_, q)| Query::Not(Box::new(q)));
    let nested = token(lit("(")).then(query).then(token(lit(")"))).map(|((_, q), _)| q);
    let range = word()
        .then(lit(":"))
        .then(number)
        .then(lit(".."))
        .then(number)
        .map(|((((f, _), a), _), b)| Query::Range(f, a..b));
    let field = word().then(lit(":")).then(word()).map(|((f, _), w)| Query::Term { field: Some(f), word: w });
    let bare = word().map(|word| Query::Term { field: None, word });
    token(negated.or(nested).or(range).or(field).or(bare)).parse(input)
}

fn query(input: &str) -> ParseResult<'_, Query<'_>> {
    fn one<'q>(f: fn(Vec<Query<'q>>) -> Query<'q>, mut v: Vec<Query<'q>>) -> Query<'q> {
        if v.len() == 1 { v.remove(0) } else { f(v) }
    }
    let all = |i| atom.many().at_least(1).parse(i).map(|(v, r)| (one(all_of, v), r));
    all.separated(token(lit("|"))).map(|v| one(any_of, v)).parse(input)
}
fn all_of(v: Vec<Query<'_>>) -> Query<'_> {
    Query::All(v)
}
fn any_of(v: Vec<Query<'_>>) -> Query<'_> {
    Query::Any(v)
}

struct Doc<'d> {
    fields: BTreeMap<&'d str, &'d str>,
}
impl<'d> Doc<'d> {
    fn new(src: &'d str) -> Self {
        let pair = word().then(token(lit("="))).then(token(span("a value", |c| c != ',')));
        let (pairs, _) = pair.separated(token(lit(","))).parse(src).unwrap();
        Doc { fields: pairs.into_iter().map(|((k, _), v)| (k, v)).collect() }
    }
    fn get<'q>(&self, field: &'q str) -> &'d str {
        self.fields.get(field).copied().unwrap_or("")
    }
    fn matches(&self, q: &Query<'_>) -> bool {
        match q {
            Query::Term { field: Some(f), word } => self.get(f).split(' ').any(|w| w == *word),
            Query::Term { field: None, word } => self.fields.values().any(|v| v.contains(word)),
            Query::Range(f, r) => self.get(f).parse().is_ok_and(|n| r.contains(&n)),
            Query::All(v) => v.iter().all(|q| self.matches(q)),
            Query::Any(v) => v.iter().any(|q| self.matches(q)),
            Query::Not(q) => !self.matches(q),
        }
    }
}

fn longest<'a, 'b: 'a>(a: &'a str, b: &'b str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}

fn show<T: Debug>(r: ParseResult<'_, T>) {
    match r {
        Ok((t, "")) => println!("{t:?}"),
        Ok((t, rest)) => println!("{t:?} then {rest:?}"),
        Err(Failure { expected, rest }) => println!("expected {expected} at {rest:?}"),
    }
}

fn main() {
    let docs: Vec<Doc> = [
        "title=red fish, year=1960",
        "title=blue fish, year=1975, tag=sea",
        "title=green eggs, year=1960, author=seuss",
    ]
    .map(Doc::new)
    .into();
    for q in ["fish", "title:fish !red", "year:1950..1970", "(red | blue) fish | author:seuss", "!(fish | eggs)", "year:1960 sea", "a:1..99999999999"] {
        let r = query(q);
        if let Ok((q, "")) = &r {
            let hits: Vec<&str> = docs.iter().filter(|d| d.matches(q)).map(|d| d.get("title")).collect();
            println!("{q:?}\n  -> {hits:?}");
        } else {
            show(r);
        }
    }
    show(query("(a b"));
    show(query("a | "));
    show(query("%"));
    let table = [("n", number.map(|n| n.to_string()).dyned()), ("w", word().map(str::to_uppercase).dyned())];
    for (name, p) in &table {
        print!("{name} ");
        show(p.parse("12ab"));
    }
    let title;
    {
        let local = String::from("title");
        title = docs[1].get(&local);
    }
    println!("{title} {}", longest(title, "a much longer literal"));
}
