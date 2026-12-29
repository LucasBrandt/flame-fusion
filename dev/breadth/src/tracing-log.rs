//# tracing-log = "0.2"
//# log = "0.4"
//# tracing-subscriber = { version = "0.3", default-features = false, features = ["fmt"] }
//# tracing = "0.1"
fn main() {
    tracing_log::LogTracer::init().unwrap();
    let s = tracing_subscriber::fmt().without_time().with_writer(std::io::stdout).finish();
    tracing::subscriber::set_global_default(s).unwrap();
    log::info!("from log {}", 1);
    log::warn!(target: "elsewhere", "careful");
    log::trace!("no");
    println!("{:?}", tracing_log::AsTrace::as_trace(&log::Level::Error));
}
