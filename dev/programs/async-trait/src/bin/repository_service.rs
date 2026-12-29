//! dyn-compatible async traits: a service over a mocked repository, with errors.
use async_trait::async_trait;
use std::collections::BTreeMap;
use std::fmt;
use std::future::Future;
use std::pin::{pin, Pin};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

struct NoopWaker;
impl Wake for NoopWaker {
    fn wake(self: Arc<Self>) {}
}

fn block_on<F: Future>(future: F) -> F::Output {
    let waker = Waker::from(Arc::new(NoopWaker));
    let mut cx = Context::from_waker(&waker);
    let mut future = pin!(future);
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}

/// Pending the first `n` times it is polled.
struct Latency(u32);

impl Future for Latency {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 == 0 {
            return Poll::Ready(());
        }
        self.0 -= 1;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

#[derive(Debug, Clone, PartialEq)]
struct User { id: u32, name: String }

#[derive(Debug, PartialEq)]
enum RepoError {
    NotFound(u32),
    Duplicate { id: u32, name: String },
}

impl fmt::Display for RepoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RepoError::NotFound(id) => write!(f, "user {id} not found"),
            RepoError::Duplicate { id, name } => write!(f, "id {id} is taken by {name}"),
        }
    }
}

impl std::error::Error for RepoError {}

#[async_trait]
trait Repository: Send + Sync {
    async fn find(&self, id: u32) -> Result<User, RepoError>;
    async fn save(&self, user: User) -> Result<(), RepoError>;
    async fn rename(&self, id: u32, name: &str) -> Result<User, RepoError>;
}

#[derive(Default)]
struct InMemory {
    users: Mutex<BTreeMap<u32, User>>,
}

#[async_trait]
impl Repository for InMemory {
    async fn find(&self, id: u32) -> Result<User, RepoError> {
        Latency(2).await;
        self.users.lock().unwrap().get(&id).cloned().ok_or(RepoError::NotFound(id))
    }
    async fn save(&self, user: User) -> Result<(), RepoError> {
        if let Ok(old) = self.find(user.id).await {
            return Err(RepoError::Duplicate { id: old.id, name: old.name });
        }
        self.users.lock().unwrap().insert(user.id, user);
        Ok(())
    }
    async fn rename(&self, id: u32, name: &str) -> Result<User, RepoError> {
        let user = User { name: name.to_owned(), ..self.find(id).await? };
        self.users.lock().unwrap().insert(id, user.clone());
        Ok(user)
    }
}

async fn greet(repo: &dyn Repository, id: u32) -> Result<String, Box<dyn std::error::Error>> {
    Ok(format!("Hello, {}!", repo.find(id).await?.name))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let repo: Arc<dyn Repository> = Arc::new(InMemory::default());
    let shared = Arc::clone(&repo);
    block_on(async move {
        for (id, name) in [(1, "Ada"), (2, "Grace"), (1, "Alan")] {
            println!("save {name}: {:?}", shared.save(User { id, name: name.into() }).await);
        }
        println!("{:?}", shared.rename(2, "Hopper").await);
        println!("{:?}", shared.rename(9, "Nobody").await.map_err(|e| e.to_string()));
    });
    println!("{}", block_on(greet(&*repo, 1))?);
    println!("{}", block_on(greet(repo.as_ref(), 3))?);
    Ok(())
}
