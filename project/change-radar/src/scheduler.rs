use beacon::{check, load, save};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

pub fn spawn(
    data: PathBuf,
    interval: Duration,
    lock: Arc<Mutex<()>>,
) -> std::io::Result<thread::JoinHandle<()>> {
    if interval < Duration::from_secs(60) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "minimum polling interval is 60 seconds",
        ));
    }
    thread::Builder::new()
        .name("beacon-scheduler".into())
        .spawn(move || {
            let mut next = Instant::now() + interval;
            loop {
                thread::sleep(next.saturating_duration_since(Instant::now()));
                next += interval;
                let _guard = match lock.lock() {
                    Ok(guard) => guard,
                    Err(_) => {
                        eprintln!("scheduler store lock poisoned");
                        continue;
                    }
                };
                match load(&data) {
                    Ok(mut store) => {
                        let result = check(&mut store, None);
                        if let Err(error) = save(&data, &store) {
                            eprintln!("scheduled check persistence failed: {error}");
                        }
                        eprintln!(
                            "scheduled check status={} checked={} failed={} added={} revised={}",
                            result.status,
                            result.checked,
                            result.failed,
                            result.added,
                            result.revised
                        );
                    }
                    Err(error) => eprintln!("scheduled check could not load local store: {error}"),
                }
            }
        })
}
