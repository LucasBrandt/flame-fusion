//! A logger that keeps its lines, with levels per module.
use log::{debug, error, info, log_enabled, trace, warn, Level, LevelFilter, Log, Metadata, Record};
use std::sync::Mutex;

struct Memory {
    lines: Mutex<Vec<String>>,
}

impl Log for Memory {
    fn enabled(&self, metadata: &Metadata) -> bool {
        let most = if metadata.target().ends_with("db") { Level::Trace } else { Level::Info };
        metadata.level() <= most
    }
    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            let line = format!("[{:<5}] {}: {}", record.level(), record.target(), record.args());
            self.lines.lock().unwrap().push(line);
        }
    }
    fn flush(&self) {
        for (i, line) in self.lines.lock().unwrap().drain(..).enumerate() {
            println!("{i:02} {line}");
        }
    }
}

static LOGGER: Memory = Memory { lines: Mutex::new(Vec::new()) };

mod db {
    use log::{debug, trace};
    pub fn query(sql: &str) -> usize {
        trace!("parsing {sql:?}");
        let rows = sql.split_whitespace().count();
        debug!("{} rows", rows);
        rows
    }
}

fn main() {
    log::set_logger(&LOGGER).map(|()| log::set_max_level(LevelFilter::Trace)).unwrap();
    info!("starting");
    debug!("not to be seen");
    let rows = db::query("select * from users");
    if rows > 3 {
        warn!(target: "limits", "{rows} rows is a lot");
    }
    trace!("hidden");
    error!("exit code {code}", code = 3);
    println!("debug enabled here: {}", log_enabled!(Level::Debug));
    println!("second logger: {}", log::set_logger(&LOGGER).unwrap_err());
    log::logger().flush();
    log::set_max_level(LevelFilter::Off);
    error!("nobody hears this");
    log::logger().flush();
    println!("{:?} {:?} {}", log::max_level(), "warn".parse::<Level>(), "loud".parse::<LevelFilter>().is_err());
}
