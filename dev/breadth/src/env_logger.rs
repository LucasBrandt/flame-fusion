//# env_logger = "0.11"
//# log = "0.4"
use std::io::Write;
fn main() {
    env_logger::Builder::new().parse_filters("warn,app=debug").target(env_logger::Target::Stdout)
        .format(|b, r| writeln!(b, "[{} {}] {}", r.level(), r.target(), r.args())).init();
    log::info!("no");
    log::error!("this is an error {}", 1);
    log::debug!(target: "app", "seen");
    println!("{:?} {}", log::max_level(), log::log_enabled!(target: "app", log::Level::Trace));
}
