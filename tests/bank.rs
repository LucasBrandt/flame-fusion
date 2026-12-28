use std::collections::HashMap;
mod money {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
    pub struct Cents(pub i64);
    impl std::ops::Add for Cents {
        type Output = Cents;
        fn add(self, o: Cents) -> Cents {
            Cents(self.0 + o.0)
        }
    }
    impl std::iter::Sum for Cents {
        fn sum<I: Iterator<Item = Cents>>(it: I) -> Cents {
            it.fold(Cents(0), |a, b| a + b)
        }
    }
}
use money::Cents;
#[derive(Debug)]
struct Account {
    id: u32,
    owner: String,
    balance: Cents,
    history: Vec<Tx>,
}
#[derive(Debug, Clone)]
enum Tx {
    Deposit(Cents),
    Withdraw(Cents),
    Transfer { to: u32, amount: Cents },
}
#[derive(Default)]
struct Bank {
    accounts: HashMap<u32, Account>,
    next: u32,
}
impl Bank {
    fn open(&mut self, owner: &str) -> u32 {
        self.next += 1;
        let id = self.next;
        self.accounts.insert(
            id,
            Account {
                id,
                owner: owner.to_owned(),
                balance: Cents(0),
                history: Vec::new(),
            },
        );
        id
    }
    fn apply(&mut self, id: u32, tx: Tx) -> Result<Cents, String> {
        let acct = self.accounts.get_mut(&id).ok_or("no such account")?;
        match &tx {
            Tx::Deposit(c) => acct.balance.0 += c.0,
            Tx::Withdraw(c) if acct.balance < *c => {
                return Err(format!("{} has only {}", acct.owner, acct.balance.0))
            }
            Tx::Withdraw(c) => acct.balance.0 -= c.0,
            Tx::Transfer { to, amount } => {
                let (to, amount) = (*to, *amount);
                acct.balance.0 -= amount.0;
                if let Some(dst) = self.accounts.get_mut(&to) {
                    dst.balance = dst.balance + amount;
                } else {
                    return Err("bad dst".into());
                }
            }
        }
        let acct = self.accounts.get_mut(&id).unwrap();
        acct.history.push(tx);
        Ok(acct.balance)
    }
}
fn main() {
    let mut b = Bank::default();
    let a = b.open("ann");
    let c = b.open("cat");
    println!("{:?}", b.apply(a, Tx::Deposit(Cents(500))));
    println!("{:?}", b.apply(a, Tx::Withdraw(Cents(900))));
    println!(
        "{:?}",
        b.apply(
            a,
            Tx::Transfer {
                to: c,
                amount: Cents(200)
            }
        )
    );
    println!("{:?}", b.apply(9, Tx::Deposit(Cents(1))));
    let mut all: Vec<&Account> = b.accounts.values().collect();
    all.sort_by_key(|a| std::cmp::Reverse(a.id));
    println!("{:#?}", all);
    let total: Cents = b.accounts.values().map(|a| a.balance).sum();
    println!("{:?}", total);
}
