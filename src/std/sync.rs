use std::time::Duration;

pub mod mpsc {
    impl<T> Receiver<T> {
        #[rb("$0.recv_timeout($1.ns)")]
        pub fn recv_timeout(&self, d: Duration) -> Result<T, RecvTimeoutError>;
    }
}
