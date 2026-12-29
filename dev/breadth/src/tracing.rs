//# tracing = "0.1"
use tracing::{debug, info, span, warn, Event, Level, Metadata, Subscriber};
use std::sync::atomic::{AtomicU64, Ordering};
struct Log(AtomicU64);
struct Show(String);
impl tracing::field::Visit for Show {
    fn record_debug(&mut self, f: &tracing::field::Field, v: &dyn std::fmt::Debug) {
        self.0 += &format!(" {f}={v:?}");
    }
}
impl Subscriber for Log {
    fn enabled(&self, _: &Metadata<'_>) -> bool { true }
    fn new_span(&self, a: &span::Attributes<'_>) -> span::Id {
        let mut s = Show(String::new());
        a.record(&mut s);
        println!("new {}{}", a.metadata().name(), s.0);
        span::Id::from_u64(self.0.fetch_add(1, Ordering::SeqCst) + 1)
    }
    fn record(&self, _: &span::Id, _: &span::Record<'_>) {}
    fn record_follows_from(&self, _: &span::Id, _: &span::Id) {}
    fn event(&self, e: &Event<'_>) {
        let mut s = Show(String::new());
        e.record(&mut s);
        println!("{}{}", e.metadata().level(), s.0);
    }
    fn enter(&self, id: &span::Id) { println!("enter {}", id.into_u64()) }
    fn exit(&self, id: &span::Id) { println!("exit {}", id.into_u64()) }
}
#[tracing::instrument]
fn shave(yak: usize) -> usize {
    debug!(excitement = "yay!", "hello! I'm gonna shave a yak.");
    if yak == 2 { warn!(?yak, "could not locate yak!") }
    yak * 2
}
fn main() {
    tracing::subscriber::set_global_default(Log(AtomicU64::new(0))).unwrap();
    let span = span!(Level::TRACE, "shaving_yaks", yaks = 2);
    let _enter = span.enter();
    let n: usize = (1..=2).map(shave).sum();
    info!(n, %n, "done {}", n);
}
