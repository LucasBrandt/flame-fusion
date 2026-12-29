//! Generic error types with inferred bounds, for a tiny generic storage layer.
use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::fmt::{Debug, Display};
use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum RepoError<K, E> {
    #[error("no entry for key {0}")]
    NotFound(K),
    #[error("key {key:?} already holds {existing}")]
    Conflict { key: K, existing: String },
    #[error("validation failed")]
    Invalid(#[source] E),
}

#[derive(Debug, Error, PartialEq, Clone)]
pub enum AgeError {
    #[error("age {0} is negative")]
    Negative(i32),
    #[error("age {age} exceeds {LIMIT}", LIMIT = Self::LIMIT)]
    TooOld { age: i32 },
}

impl AgeError {
    const LIMIT: i32 = 150;
}

#[derive(Debug, Error)]
#[error("batch stopped after {done} of {total}")]
struct BatchError<E: StdError + 'static> {
    done: usize,
    total: usize,
    #[source]
    reason: E,
}

trait Validate {
    type Error: StdError + 'static;
    fn validate(&self) -> Result<(), Self::Error>;
}

#[derive(Debug, Clone, PartialEq)]
struct Person {
    name: &'static str,
    age: i32,
}

impl Validate for Person {
    type Error = AgeError;
    fn validate(&self) -> Result<(), AgeError> {
        match self.age {
            age @ ..=-1 => Err(AgeError::Negative(age)),
            age if age > AgeError::LIMIT => Err(AgeError::TooOld { age }),
            _ => Ok(()),
        }
    }
}

struct Repo<K, V> {
    items: BTreeMap<K, V>,
}

impl<K: Ord + Clone + Debug + Display + 'static, V: Validate + Debug> Repo<K, V> {
    fn insert(&mut self, key: K, value: V) -> Result<&V, RepoError<K, V::Error>> {
        value.validate().map_err(RepoError::Invalid)?;
        if let Some(old) = self.items.get(&key) {
            return Err(RepoError::Conflict { existing: format!("{old:?}"), key });
        }
        Ok(self.items.entry(key).or_insert(value))
    }

    fn get(&self, key: &K) -> Result<&V, RepoError<K, V::Error>> {
        self.items.get(key).ok_or_else(|| RepoError::NotFound(key.clone()))
    }

    fn load(&mut self, batch: Vec<(K, V)>) -> Result<usize, BatchError<RepoError<K, V::Error>>> {
        let total = batch.len();
        for (done, (k, v)) in batch.into_iter().enumerate() {
            self.insert(k, v).map_err(|reason| BatchError { done, total, reason })?;
        }
        Ok(total)
    }
}

fn chain(err: &(dyn StdError + 'static)) -> String {
    std::iter::successors(Some(err), |e| (*e).source()).map(ToString::to_string).collect::<Vec<_>>().join(" <- ")
}

fn main() {
    let person = |name, age| Person { name, age };
    let mut repo: Repo<String, Person> = Repo { items: BTreeMap::new() };
    println!("{:?}", repo.insert("ada".into(), person("Ada", 36)));
    println!("{:?}", repo.insert("ada".into(), person("Imposter", 1)));
    println!("{}", chain(&repo.get(&"bob".to_string()).unwrap_err()));
    println!("{}", repo.insert("x".into(), person("X", -4)) == Err(RepoError::Invalid(AgeError::Negative(-4))));

    let mut by_id = Repo { items: BTreeMap::new() };
    println!("{:?}", by_id.load(vec![(1u8, person("A", 1)), (2, person("B", 2))]).unwrap());
    let batches = [vec![(3, person("C", 3)), (4, person("D", 400))], vec![(1, person("E", 5))]];
    let errors: Vec<_> = batches.into_iter().filter_map(|b| by_id.load(b).err()).collect();
    for e in &errors {
        println!("{}", chain(e));
        let inner = e.source().and_then(|s| s.source()).and_then(|s| s.downcast_ref::<AgeError>());
        println!("  innermost age error: {inner:?}");
    }
    println!("stored: {:?}", by_id.items.keys().collect::<Vec<_>>());
    by_id.get(&99).unwrap();
}
