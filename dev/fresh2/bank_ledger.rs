use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::error::Error;
use std::fmt;
use std::iter::Sum;
use std::ops::{Add, AddAssign, Neg, Sub, SubAssign};

/// Amount in cents.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Money(i64);

impl Money {
    const ZERO: Money = Money(0);

    fn parse(s: &str) -> Result<Money, ParseMoneyError> {
        let err = |reason| ParseMoneyError { input: s.to_string(), reason };
        let (sign, digits) = match s.as_bytes() {
            [] => return Err(err("empty")),
            [b'-', ..] => (-1, &s[1..]),
            _ => (1, s),
        };
        let (whole, frac) = digits.split_once('.').unwrap_or((digits, "0"));
        let whole: i64 = whole.replace(',', "").parse().map_err(|_| err("bad whole part"))?;
        let cents: i64 = match frac.len() {
            1 => frac.parse::<i64>().map(|c| c * 10),
            2 => frac.parse(),
            _ => return Err(err("expected one or two decimals")),
        }
        .map_err(|_| err("bad cents"))?;
        whole
            .checked_mul(100)
            .and_then(|w| w.checked_add(cents))
            .map(|c| Money(sign * c))
            .ok_or_else(|| err("too large"))
    }

    fn percent(self, basis_points: i64) -> Money {
        // round half to even
        let n = self.0 * basis_points;
        let (q, r) = (n.div_euclid(10_000), n.rem_euclid(10_000));
        Money(match r.cmp(&5_000) {
            std::cmp::Ordering::Less => q,
            std::cmp::Ordering::Greater => q + 1,
            std::cmp::Ordering::Equal => q + (q & 1),
        })
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let abs = self.0.unsigned_abs();
        let whole = (abs / 100).to_string();
        let mut grouped = String::new();
        for (i, c) in whole.chars().enumerate() {
            if i > 0 && (whole.len() - i) % 3 == 0 {
                grouped.push(',');
            }
            grouped.push(c);
        }
        f.pad_integral(self.0 >= 0, "", &format!("{grouped}.{:02}", abs % 100))
    }
}

impl fmt::Debug for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${self}")
    }
}

macro_rules! money_ops {
    ($($tr:ident $f:ident $tra:ident $fa:ident $op:tt;)*) => {$(
        impl $tr for Money { type Output = Money; fn $f(self, o: Money) -> Money { Money(self.0 $op o.0) } }
        impl $tra for Money { fn $fa(&mut self, o: Money) { *self = *self $op o; } }
    )*};
}
money_ops! {
    Add add AddAssign add_assign +;
    Sub sub SubAssign sub_assign -;
}
impl Neg for Money {
    type Output = Self;
    fn neg(self) -> Self { Money(-self.0) }
}
impl Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money { iter.fold(Money::ZERO, Add::add) }
}
impl<'a> Sum<&'a Money> for Money {
    fn sum<I: Iterator<Item = &'a Money>>(iter: I) -> Money { iter.copied().sum() }
}

#[derive(Debug, Clone, PartialEq)]
struct ParseMoneyError { input: String, reason: &'static str }

impl fmt::Display for ParseMoneyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid amount {:?}: {}", self.input, self.reason)
    }
}
impl Error for ParseMoneyError {}

#[derive(Debug)]
#[non_exhaustive]
enum LedgerError {
    UnknownAccount(String),
    Insufficient { account: String, needed: Money, available: Money },
    Unbalanced(Money),
    Duplicate(u64),
    Script { line: usize, source: Box<dyn Error + Send + Sync> },
}

impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use LedgerError::*;
        match self {
            UnknownAccount(a) => write!(f, "no account `{a}`"),
            Insufficient { account, needed, available } => {
                write!(f, "`{account}` has {available}, needs {needed}")
            }
            Unbalanced(by) => write!(f, "postings do not balance (off by {by:+})"),
            Duplicate(id) => write!(f, "transaction #{id} was already posted"),
            Script { line, .. } => write!(f, "script failed on line {line}"),
        }
    }
}

impl Error for LedgerError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        if let LedgerError::Script { source, .. } = self { Some(source.as_ref()) } else { None }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Kind { Asset, Liability, Income, Expense }

#[derive(Debug)]
struct Account { kind: Kind, balance: Money, history: VecDeque<(u64, Money)>, overdraft: Money }

#[derive(Default)]
struct Ledger {
    accounts: HashMap<String, Account>,
    posted: HashSet<u64>,
    next_id: u64,
}

impl Ledger {
    const HISTORY: usize = 3;

    fn open(&mut self, name: &str, kind: Kind, overdraft: Money) {
        self.accounts.entry(name.to_string()).or_insert_with(|| Account {
            kind,
            balance: Money::ZERO,
            history: VecDeque::with_capacity(Self::HISTORY),
            overdraft,
        });
    }

    fn post(&mut self, id: Option<u64>, postings: &[(&str, Money)]) -> Result<u64, LedgerError> {
        let id = id.unwrap_or(self.next_id + 1);
        if self.posted.contains(&id) {
            return Err(LedgerError::Duplicate(id));
        }
        let off: Money = postings.iter().map(|&(_, m)| m).sum();
        if off != Money::ZERO {
            return Err(LedgerError::Unbalanced(off));
        }
        // validate everything first: a failed transaction must not leave traces
        for (name, amount) in postings {
            let acc = self.accounts.get(*name).ok_or_else(|| LedgerError::UnknownAccount(name.to_string()))?;
            if acc.kind == Kind::Asset && acc.balance + *amount < -acc.overdraft {
                return Err(LedgerError::Insufficient {
                    account: name.to_string(),
                    needed: -*amount,
                    available: acc.balance + acc.overdraft,
                });
            }
        }
        for &(name, amount) in postings {
            let acc = self.accounts.get_mut(name).unwrap();
            acc.balance += amount;
            if acc.history.len() == Self::HISTORY {
                acc.history.pop_front();
            }
            acc.history.push_back((id, amount));
        }
        self.posted.insert(id);
        self.next_id = self.next_id.max(id);
        Ok(id)
    }

    fn accrue(&mut self, basis_points: i64) -> Result<Vec<(String, Money)>, LedgerError> {
        let mut due: Vec<(String, Money)> = self
            .accounts
            .iter()
            .filter(|(_, a)| a.kind == Kind::Asset && a.balance > Money::ZERO)
            .map(|(n, a)| (n.clone(), a.balance.percent(basis_points)))
            .filter(|(_, m)| *m != Money::ZERO)
            .collect();
        due.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        for (name, m) in &due {
            self.post(None, &[(name, *m), ("interest", -*m)])?;
        }
        Ok(due)
    }

    fn report(&self) {
        let mut by_kind: BTreeMap<Kind, Vec<(&str, &Account)>> = BTreeMap::new();
        for (name, acc) in &self.accounts {
            by_kind.entry(acc.kind).or_default().push((name, acc));
        }
        println!("{:=<44}", "");
        for (kind, mut list) in by_kind {
            list.sort_by_key(|&(n, _)| n);
            println!("{kind:?}");
            for (name, acc) in &list {
                println!("  {name:<12}{:>14}  {:?}", acc.balance, acc.history.iter().map(|h| h.1).collect::<Vec<_>>());
            }
            println!("  {:<12}{:>14}", "", list.iter().map(|(_, a)| a.balance).sum::<Money>());
        }
        let total: Money = self.accounts.values().map(|a| &a.balance).sum();
        println!("{:=<44}\nsum {total:?}", "");
    }
}

fn run_script(ledger: &mut Ledger, script: &str) -> Result<usize, LedgerError> {
    fn step(ledger: &mut Ledger, line: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
        let mut words = line.split_whitespace();
        match words.next() {
            Some("move") => {
                let (Some(from), Some(to), Some(amount)) = (words.next(), words.next(), words.next()) else {
                    return Err("usage: move FROM TO AMOUNT".into());
                };
                let m = Money::parse(amount)?;
                let id = words.next().map(|w| w.trim_start_matches('#').parse()).transpose()?;
                ledger.post(id, &[(from, -m), (to, m)]).map_err(|e| e.to_string())?;
                Ok(())
            }
            Some(other) => Err(format!("unknown command {other}"))?,
            None => Ok(()),
        }
    }
    let mut n = 0;
    for (i, line) in script.lines().enumerate() {
        let line = line.split("//").next().unwrap().trim();
        if line.is_empty() {
            continue;
        }
        step(ledger, line).map_err(|source| LedgerError::Script { line: i + 1, source })?;
        n += 1;
    }
    Ok(n)
}

fn print_chain(e: &dyn Error) {
    let mut depth = 0;
    let mut cur = Some(e);
    while let Some(e) = cur {
        println!("{:indent$}{}{e}", "", if depth > 0 { "caused by: " } else { "error: " }, indent = depth * 2);
        cur = e.source();
        depth += 1;
    }
}

fn main() {
    for s in ["12.34", "-0.5", "1,234,567.89", "", "1.234", "abc", "7.x9", "92233720368547758.08", "1.-5"] {
        match Money::parse(s) {
            Ok(m) => println!("{s:>14} -> {m:>+16} {m:?}"),
            Err(e) => println!("{s:>14} -> {e}"),
        }
    }
    println!("[{:012}] [{:<12}] [{:^+12}] [{:+}]", Money(-123456), Money(5), Money(99999999), Money(0));
    println!("{:?}", [25, 35, 45, 55, -25, -35].map(|c| Money(c * 100).percent(10)));

    let mut l = Ledger::default();
    l.open("checking", Kind::Asset, Money(50_000));
    l.open("savings", Kind::Asset, Money::ZERO);
    l.open("cash", Kind::Asset, Money::ZERO);
    l.open("card", Kind::Liability, Money::ZERO);
    l.open("salary", Kind::Income, Money::ZERO);
    l.open("interest", Kind::Income, Money::ZERO);
    l.open("food", Kind::Expense, Money::ZERO);

    let scripts = [
        "move salary checking 3,200.00\nmove checking savings 1000 // rainy day\n\nmove checking cash 80.5",
        "move cash food 12.25\nmove card food 61.40\nmove cash food 100",
        "move salary checking 1.00 #40\nmove salary checking 1.00 #40",
        "move salary checking 1.00 #x",
        "move salary checking",
        "move salary checking 9.999",
        "move cash pocket 1",
        "steal checking",
        "move checking savings 2500",
    ];
    for s in &scripts {
        match run_script(&mut l, s) {
            Ok(n) => println!("ok, {n} commands"),
            Err(e) => print_chain(&e),
        }
    }
    println!("{}", l.post(None, &[("cash", Money(100)), ("food", Money(-1))]).unwrap_err());
    println!("{:?}", l.accrue(125));
    l.report();

    let err = l.post(Some(1), &[]).unwrap_err();
    println!("{err:?}");
    let r: Result<u64, LedgerError> = l.post(None, &[("cash", Money(-1_000_000)), ("food", Money(1_000_000))]);
    r.expect("the last posting must succeed");
}
