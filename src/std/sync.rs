use std::error::Error;
use std::fmt;
use std::time::{Duration, Instant};

pub type LockResult<T> = Result<T, PoisonError<T>>;
pub type TryLockResult<T> = Result<T, TryLockError<T>>;

pub enum TryLockError<T> {
    Poisoned(PoisonError<T>),
    WouldBlock,
}

impl<T> fmt::Debug for TryLockError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // As a &str, quotes and all.
        let text = match self {
            TryLockError::Poisoned(_) => "Poisoned(..)",
            TryLockError::WouldBlock => "WouldBlock",
        };
        fmt::Debug::fmt(text, f)
    }
}

impl<T> fmt::Display for TryLockError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            TryLockError::Poisoned(_) => "poisoned lock: another task failed inside",
            TryLockError::WouldBlock => "try_lock failed because the operation would block",
        })
    }
}

impl<T> Error for TryLockError<T> {}

impl<T> From<PoisonError<T>> for TryLockError<T> {
    fn from(e: PoisonError<T>) -> TryLockError<T> {
        TryLockError::Poisoned(e)
    }
}

fn tried<T>(r: Option<Result<T, PoisonError<T>>>) -> Result<T, TryLockError<T>> {
    match r {
        None => Err(TryLockError::WouldBlock),
        Some(Ok(guard)) => Ok(guard),
        Some(Err(e)) => Err(TryLockError::Poisoned(e)),
    }
}

#[rb("$1.try_guard")]
fn try_guard<T>(m: &Mutex<T>) -> Option<Result<MutexGuard<'_, T>, PoisonError<MutexGuard<'_, T>>>>;
#[rb("$1.try_read_guard")]
fn try_read_guard<T>(m: &RwLock<T>) -> Option<Result<RwLockReadGuard<'_, T>, PoisonError<RwLockReadGuard<'_, T>>>>;
#[rb("$1.try_write_guard")]
fn try_write_guard<T>(m: &RwLock<T>) -> Option<Result<RwLockWriteGuard<'_, T>, PoisonError<RwLockWriteGuard<'_, T>>>>;

impl<T> Mutex<T> {
    pub fn try_lock(&self) -> Result<MutexGuard<'_, T>, TryLockError<MutexGuard<'_, T>>> {
        tried(try_guard(self))
    }
}

impl<T> RwLock<T> {
    pub fn try_read(&self) -> Result<RwLockReadGuard<'_, T>, TryLockError<RwLockReadGuard<'_, T>>> {
        tried(try_read_guard(self))
    }

    pub fn try_write(&self) -> Result<RwLockWriteGuard<'_, T>, TryLockError<RwLockWriteGuard<'_, T>>> {
        tried(try_write_guard(self))
    }
}

// ---- Condvar and Barrier ----

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub struct WaitTimeoutResult(bool);

impl WaitTimeoutResult {
    pub fn timed_out(&self) -> bool {
        self.0
    }
}

#[rb("$1.wait_up_to($2, $3)")]
fn wait_up_to<T>(cv: &Condvar, guard: &MutexGuard<'_, T>, ns: u128) -> bool;
#[rb("$1.cell.is_poisoned")]
fn spoiled<T>(guard: &MutexGuard<'_, T>) -> bool;

impl Condvar {
    pub fn wait_timeout<'a, T>(&self, guard: MutexGuard<'a, T>, dur: Duration) -> Result<(MutexGuard<'a, T>, WaitTimeoutResult), PoisonError<(MutexGuard<'a, T>, WaitTimeoutResult)>> {
        let woken = wait_up_to(self, &guard, dur.as_nanos());
        let poisoned = spoiled(&guard);
        let out = (guard, WaitTimeoutResult(!woken));
        if poisoned { Err(PoisonError::new(out)) } else { Ok(out) }
    }

    pub fn wait_timeout_ms<'a, T>(&self, guard: MutexGuard<'a, T>, ms: u32) -> Result<(MutexGuard<'a, T>, bool), PoisonError<(MutexGuard<'a, T>, bool)>> {
        let woken = wait_up_to(self, &guard, ms as u128 * 1_000_000);
        let poisoned = spoiled(&guard);
        if poisoned { Err(PoisonError::new((guard, woken))) } else { Ok((guard, woken)) }
    }

    pub fn wait_timeout_while<'a, T, F: FnMut(&mut T) -> bool>(&self, guard: MutexGuard<'a, T>, dur: Duration, condition: F) -> Result<(MutexGuard<'a, T>, WaitTimeoutResult), PoisonError<(MutexGuard<'a, T>, WaitTimeoutResult)>> {
        let mut guard = guard;
        let start = Instant::now();
        loop {
            if !condition(&mut *guard) {
                return Ok((guard, WaitTimeoutResult(false)));
            }
            match dur.checked_sub(start.elapsed()) {
                Some(left) => {
                    wait_up_to(self, &guard, left.as_nanos());
                }
                None => return Ok((guard, WaitTimeoutResult(true))),
            }
        }
    }
}

pub struct BarrierWaitResult(bool);

impl BarrierWaitResult {
    pub fn is_leader(&self) -> bool {
        self.0
    }
}

impl fmt::Debug for BarrierWaitResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BarrierWaitResult").field("is_leader", &self.is_leader()).finish()
    }
}

#[rb("$1.wait")]
fn arrive(b: &Barrier) -> bool;

impl Barrier {
    pub fn wait(&self) -> BarrierWaitResult {
        BarrierWaitResult(arrive(self))
    }
}

// ---- Once ----

pub struct OnceState {
    poisoned: bool,
}

impl OnceState {
    pub fn is_poisoned(&self) -> bool {
        self.poisoned
    }
}

impl fmt::Debug for OnceState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OnceState").field("poisoned", &self.poisoned).finish()
    }
}

#[rb("$1.call_once(true)")]
fn call_forced<F: Fn(bool)>(once: &Once, f: F);

impl Once {
    pub fn call_once_force<F: FnOnce(&OnceState)>(&self, f: F) {
        call_forced(self, |poisoned: bool| f(&OnceState { poisoned }));
    }
}

pub const ONCE_INIT: Once = Once::new();

pub mod atomic {
    pub const ATOMIC_BOOL_INIT: AtomicBool = AtomicBool::new(false);
    pub const ATOMIC_ISIZE_INIT: AtomicIsize = AtomicIsize::new(0);
    pub const ATOMIC_USIZE_INIT: AtomicUsize = AtomicUsize::new(0);
}

pub mod mpsc {
    use std::time::Duration;

    impl<T> Receiver<T> {
        #[rb("$0.recv_timeout($1.ns)")]
        pub fn recv_timeout(&self, d: Duration) -> Result<T, RecvTimeoutError>;
    }
}
