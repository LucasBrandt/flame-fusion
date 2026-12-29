//# tracing-core = "0.1"
//# tracing = "0.1"
use tracing_core::{dispatcher, field, span, Dispatch, Event, Level, Metadata, Subscriber};
struct Print;
struct Visit;
impl field::Visit for Visit {
    fn record_debug(&mut self, f: &field::Field, v: &dyn std::fmt::Debug) {
        println!("  {} = {:?}", f.name(), v);
    }
}
impl Subscriber for Print {
    fn enabled(&self, m: &Metadata<'_>) -> bool { *m.level() <= Level::INFO }
    fn new_span(&self, _: &span::Attributes<'_>) -> span::Id { span::Id::from_u64(1) }
    fn record(&self, _: &span::Id, _: &span::Record<'_>) {}
    fn record_follows_from(&self, _: &span::Id, _: &span::Id) {}
    fn event(&self, e: &Event<'_>) {
        println!("{} {}", e.metadata().level(), e.metadata().fields());
        e.record(&mut Visit);
    }
    fn enter(&self, _: &span::Id) {}
    fn exit(&self, _: &span::Id) {}
}
fn main() {
    let d = Dispatch::new(Print);
    dispatcher::with_default(&d, || {
        tracing::info!(a = 1, "hello");
        tracing::debug!("not seen");
        println!("{}", dispatcher::get_default(|d| d.is::<Print>()));
    });
    println!("{:?} {}", "warn".parse::<Level>(), Level::WARN < Level::INFO);
}
