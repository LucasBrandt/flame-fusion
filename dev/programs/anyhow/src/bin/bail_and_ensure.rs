//! bail!, ensure! (with and without a message) and anyhow! in a bank ledger.
use anyhow::{anyhow, bail, ensure, Result};
use std::collections::BTreeMap;

#[derive(Debug, Default)]
struct Bank {
    accounts: BTreeMap<String, i64>,
    frozen: Vec<String>,
}

impl Bank {
    fn balance(&self, name: &str) -> Result<i64> {
        self.accounts.get(name).copied().ok_or_else(|| anyhow!("unknown account {name:?}"))
    }

    fn deposit(&mut self, name: &str, amount: i64) -> Result<i64> {
        ensure!(amount > 0);
        ensure!(!name.is_empty() && name.is_ascii(), "bad account name {:?}", name);
        let entry = self.accounts.entry(name.to_string()).or_default();
        *entry = entry.checked_add(amount).ok_or(anyhow!("overflow"))?;
        Ok(*entry)
    }

    fn transfer(&mut self, from: &str, to: &str, amount: i64) -> Result<()> {
        ensure!(from != to, "cannot transfer to self");
        ensure!(!self.frozen.iter().any(|f| f == from), "account {from} is frozen");
        let available = self.balance(from)?;
        self.balance(to)?;
        if amount > available {
            bail!("insufficient funds: {from} has {available}, needs {amount} ({} short)", amount - available);
        }
        *self.accounts.get_mut(from).unwrap() -= amount;
        *self.accounts.get_mut(to).unwrap() += amount;
        Ok(())
    }

    fn execute(&mut self, command: &str) -> Result<String> {
        let words: Vec<&str> = command.split_whitespace().collect();
        Ok(match words[..] {
            [] => bail!("empty command"),
            ["deposit", who, amount] => format!("balance {}", self.deposit(who, amount.parse()?)?),
            ["transfer", from, to, amount] => {
                self.transfer(from, to, amount.parse()?)?;
                format!("{from}={} {to}={}", self.balance(from)?, self.balance(to)?)
            }
            ["freeze", who] => {
                self.frozen.push(who.into());
                format!("frozen: {}", self.frozen.join(","))
            }
            [verb @ ("deposit" | "transfer" | "freeze"), ref rest @ ..] => {
                bail!("`{verb}` does not take {} argument(s)", rest.len())
            }
            [other, ..] => bail!("unknown command {other}"),
        })
    }
}

fn check_invariants(values: &[i64], limit: usize) -> Result<()> {
    let sum: i64 = values.iter().sum();
    ensure!(values.len() <= limit);
    ensure!(sum == 0);
    ensure!(values.iter().all(|v| *v >= -100));
    Ok(())
}

fn main() {
    let mut bank = Bank::default();
    let script = "deposit ann 100\ndeposit bob 20\ntransfer ann bob 30\ntransfer bob ann 51
deposit ann -5\ndeposit bob 9223372036854775807\ndeposit zoë 1\ntransfer ann carl 1
transfer ann ann 1\ndeposit ann ten\n\nfreeze ann\ntransfer ann bob 1\nfreeze\ntransfer a b c d\nwithdraw 5";
    let mut errors = Vec::new();
    for (n, line) in script.lines().enumerate() {
        match bank.execute(line) {
            Ok(msg) => println!("{:>2}: {line:<32} {msg}", n + 1),
            Err(e) => {
                println!("{:>2}: {line:<32} ERROR {e}", n + 1);
                errors.push(e.context(format!("line {}", n + 1)));
            }
        }
    }
    println!("{bank:?}");

    for (values, limit) in [(&[1, -1][..], 2), (&[1, 2], 1), (&[1, 2], 5), (&[200, -200], 2)] {
        match check_invariants(values, limit) {
            Ok(()) => println!("{values:?} fine"),
            Err(e) => println!("{values:?} {e}"),
        }
    }
    let closure = |x: Option<u8>| -> Result<u8> {
        ensure!(matches!(x, Some(1..=9)), "digit wanted, got {x:?}");
        Ok(x.unwrap() * 2)
    };
    println!("{:?} {}", closure(Some(4)).unwrap(), closure(None).unwrap_err());

    for e in &errors {
        eprintln!("{e:#}");
    }
    std::process::exit(errors.len() as i32);
}
