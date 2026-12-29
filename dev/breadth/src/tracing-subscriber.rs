//# tracing-subscriber = { version = "0.3", features = ["env-filter"] }
//# tracing = "0.1"
use tracing::{debug, error, info, info_span};
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};
fn main() {
    tracing_subscriber::registry()
        .with(EnvFilter::new("info,other=trace"))
        .with(fmt::layer().without_time().with_ansi(false).with_writer(std::io::stdout))
        .init();
    info!(number_of_yaks = 3, "preparing to shave yaks");
    let s = info_span!("outer", id = 7);
    let _g = s.enter();
    debug!("hidden");
    debug!(target: "other", "shown");
    error!(err = ?Some(1), "failed");
}
