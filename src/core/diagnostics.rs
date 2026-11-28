use parking_lot::Mutex;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

pub fn record(channel: usize, message: impl FnOnce() -> String) {
    static CLOCKS: OnceLock<Mutex<[Option<Instant>; 4]>> = OnceLock::new();
    let mut clocks = CLOCKS
        .get_or_init(|| Mutex::new([None, None, None, None]))
        .lock();
    let now = Instant::now();
    if clocks[channel].is_some_and(|previous| now.duration_since(previous) < Duration::from_secs(1))
    {
        return;
    }
    clocks[channel] = Some(now);
    drop(clocks);
    let Ok(appdata) = std::env::var("APPDATA") else {
        return;
    };
    let directory = std::path::PathBuf::from(appdata).join("pg3d-internal");
    if fs::create_dir_all(&directory).is_err() {
        return;
    }
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(directory.join("diagnostics.log"))
    {
        let _ = writeln!(file, "r10 {}", message());
    }
}
