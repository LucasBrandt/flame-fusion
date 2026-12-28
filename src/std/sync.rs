use std::time::Duration;

pub mod atomic {
    pub const ATOMIC_BOOL_INIT: AtomicBool = AtomicBool::new(false);
    pub const ATOMIC_ISIZE_INIT: AtomicIsize = AtomicIsize::new(0);
    pub const ATOMIC_USIZE_INIT: AtomicUsize = AtomicUsize::new(0);
}

pub mod mpsc {
    impl<T> Receiver<T> {
        #[rb("$0.recv_timeout($1.ns)")]
        pub fn recv_timeout(&self, d: Duration) -> Result<T, RecvTimeoutError>;
    }
}
