//! One tracing setup for every binary.
//!
//! Filter with `VICTORY_LOG` (falls back to `RUST_LOG`), e.g.
//! `VICTORY_LOG=victory_loader=trace,info`. Debug and trace output exist
//! only in builds with the `diagnostics` feature; a plain release build
//! logs info and above whatever the filter asks for.
//!
//! `VICTORY_LOG_FILE=<path>`: every line is added to that file too, without
//! colours (`victory play` names one for each start). The file never grows
//! past [`PIECE`] bytes: there it becomes `<name>.1.log` (the one before it
//! is deleted) and a new one is started, so one run keeps at most twice that
//! on disk however long it lasts and whatever it logs.
//!
//! Lines are written by a thread of their own: the thread that logs only
//! hands its formatted line over. Writing directly where lines are logged
//! blocks submitting and title threads whenever a console pipe reader falls
//! behind during 5-second statistics bursts. A line that finds the queue
//! full is dropped and counted, never waited for. `VICTORY_LOG_SYNC=1`:
//! written where they are logged, as before.

use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, TrySendError};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// The most verbose level this build can log.
const CAP: LevelFilter = if cfg!(feature = "diagnostics") {
    LevelFilter::TRACE
} else {
    LevelFilter::INFO
};

/// Lines waiting for the writing thread at most.
const QUEUE: usize = 16_384;

/// Lines dropped because the queue was full, since the last time that was said.
static DROPPED: AtomicU64 = AtomicU64::new(0);

/// The most one piece of a run's log file holds, in bytes. A session of some
/// hours writes 10 to 25 MB; a run that logs the same error every frame used
/// to grow its file until the disk was full.
const PIECE: u64 = 32 << 20;

/// The log file, held to [`PIECE`] bytes: at that size it is renamed to
/// `<name>.1.log`, replacing the piece before it, and started again.
struct Capped {
    path: std::path::PathBuf,
    file: Option<std::fs::File>,
    written: u64,
    piece: u64,
}

impl Capped {
    fn new(path: std::path::PathBuf, file: std::fs::File, piece: u64) -> Self {
        let mut written = file.metadata().map_or(0, |m| m.len());
        // A file of a fixed name left over far past the size: not kept as the earlier piece.
        if written > piece.saturating_mul(2) && file.set_len(0).is_ok() {
            written = 0;
        }
        Self { path, file: Some(file), written, piece }
    }

    /// The earlier piece's name: `x.log` gives `x.1.log`.
    fn earlier(&self) -> std::path::PathBuf {
        self.path.with_extension("1.log")
    }

    /// Starts the file again, the piece so far kept as the earlier one. Where
    /// it cannot be renamed (another program holds it), it is emptied instead:
    /// the size is held either way.
    fn turn(&mut self) {
        self.file = None;
        let earlier = self.earlier();
        let renamed = std::fs::rename(&self.path, &earlier).is_ok();
        let mut open = std::fs::OpenOptions::new();
        if renamed {
            open.create(true).append(true);
        } else {
            open.create(true).write(true).truncate(true);
        }
        self.file = open.open(&self.path).ok();
        self.written = 0;
        if let Some(file) = self.file.as_mut() {
            let note = if renamed {
                format!("[log] this file is held to {} MB: the lines before these are in {}\n", self.piece >> 20, earlier.display())
            } else {
                format!("[log] this file is held to {} MB: the lines before these were dropped\n", self.piece >> 20)
            };
            if file.write_all(note.as_bytes()).is_ok() {
                self.written = note.len() as u64;
            }
        }
    }
}

impl Write for Capped {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if self.written > 0 && self.written + buf.len() as u64 > self.piece {
            self.turn();
        }
        // The file could not be opened again at the last turn: tried again now and then.
        if self.file.is_none() {
            self.written += buf.len() as u64;
            if self.written > 1 << 20 {
                self.written = 0;
                self.file = std::fs::OpenOptions::new().create(true).write(true).truncate(true).open(&self.path).ok();
            }
            return Ok(buf.len());
        }
        if let Some(file) = self.file.as_mut() {
            file.write_all(buf)?;
            self.written += buf.len() as u64;
        }
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Where a line goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum To {
    Console,
    File,
}

/// A formatted line on its way to the writing thread: sent when the layer is
/// done writing it (dropped).
struct Line {
    to: To,
    bytes: Vec<u8>,
    queue: SyncSender<(To, Vec<u8>)>,
}

impl Write for Line {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.bytes.extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Drop for Line {
    fn drop(&mut self) {
        if self.bytes.is_empty() {
            return;
        }
        let bytes = std::mem::take(&mut self.bytes);
        if let Err(TrySendError::Full(_) | TrySendError::Disconnected(_)) = self.queue.try_send((self.to, bytes)) {
            DROPPED.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// Makes a [`Line`] for each event, for one destination.
struct Queued {
    to: To,
    queue: SyncSender<(To, Vec<u8>)>,
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Queued {
    type Writer = Line;
    fn make_writer(&'a self) -> Line {
        Line { to: self.to, bytes: Vec::with_capacity(256), queue: self.queue.clone() }
    }
}

/// The writing thread: lines in the order they were handed over, to the
/// console and the file; a note of lines dropped, when there were some.
fn write_lines(lines: Receiver<(To, Vec<u8>)>, mut file: Option<Capped>) {
    let mut console = std::io::stderr();
    while let Ok((to, bytes)) = lines.recv() {
        match to {
            To::Console => {
                let _ = console.write_all(&bytes);
            }
            To::File => {
                if let Some(file) = file.as_mut() {
                    let _ = file.write_all(&bytes);
                }
            }
        }
        let dropped = DROPPED.swap(0, Ordering::Relaxed);
        if dropped > 0 {
            let note = format!("[log] {dropped} lines dropped: the writing thread fell behind\n");
            let _ = console.write_all(note.as_bytes());
            if let Some(file) = file.as_mut() {
                let _ = file.write_all(note.as_bytes());
            }
        }
    }
}

pub fn init(default_level: &str) {
    let filter = std::env::var("VICTORY_LOG")
        .or_else(|_| std::env::var("RUST_LOG"))
        .ok()
        .and_then(|v| EnvFilter::try_new(v).ok())
        .unwrap_or_else(|| EnvFilter::new(default_level));
    // (Opened again right after it was made: a virus scanner may hold a new
    // file for a moment, so a refusal is tried again a few times.)
    let open = |path: &std::ffi::OsString| {
        let mut tries = 0;
        loop {
            match std::fs::OpenOptions::new().create(true).append(true).open(path) {
                Ok(file) => return Some(Capped::new(std::path::PathBuf::from(path), file, PIECE)),
                Err(_) if tries < 20 => {
                    tries += 1;
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                Err(e) => {
                    eprintln!("VICTORY_LOG_FILE: no log file ({e}); this run logs to this window only");
                    return None;
                }
            }
        }
    };
    let file = std::env::var_os("VICTORY_LOG_FILE").filter(|path| !path.is_empty()).and_then(|path| open(&path));
    let sync = std::env::var_os("VICTORY_LOG_SYNC").is_some_and(|v| v == "1");
    if !sync {
        let (queue, lines) = std::sync::mpsc::sync_channel::<(To, Vec<u8>)>(QUEUE);
        let has_file = file.is_some();
        let writer_file = file;
        let started = std::thread::Builder::new()
            .name("victory-log".to_owned())
            .spawn(move || write_lines(lines, writer_file))
            .is_ok();
        if started {
            let file_layer = has_file.then(|| {
                tracing_subscriber::fmt::layer()
                    .with_target(true)
                    .with_ansi(false)
                    .with_writer(Queued { to: To::File, queue: queue.clone() })
            });
            let _ = tracing_subscriber::registry()
                .with(CAP)
                .with(filter)
                .with(tracing_subscriber::fmt::layer().with_target(true).with_writer(Queued { to: To::Console, queue }))
                .with(file_layer)
                .try_init();
            return;
        }
        // No thread for the lines: written where they are logged after all
        // (the file was handed to the thread that did not start).
        let file = std::env::var_os("VICTORY_LOG_FILE").filter(|path| !path.is_empty()).and_then(|path| open(&path));
        init_sync(filter, file);
        return;
    }
    init_sync(filter, file);
}

/// Lines written where they are logged (`VICTORY_LOG_SYNC=1`), as before.
fn init_sync(filter: EnvFilter, file: Option<Capped>) {
    let file = file.map(|file| {
        tracing_subscriber::fmt::layer()
            .with_target(true)
            .with_ansi(false)
            .with_writer(std::sync::Mutex::new(file))
    });
    let _ = tracing_subscriber::registry()
        .with(CAP)
        .with(filter)
        .with(tracing_subscriber::fmt::layer().with_target(true).with_writer(std::io::stderr))
        .with(file)
        .try_init();
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracing_subscriber::fmt::MakeWriter;

    #[test]
    fn the_log_file_is_held_to_two_pieces() {
        let dir = std::env::temp_dir().join(format!("victory-log-cap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("victory-nvidia-play-x.log");
        let file = std::fs::OpenOptions::new().create(true).append(true).open(&path).unwrap();
        let mut log = Capped::new(path.clone(), file, 1000);
        let line = [b'a'; 99];
        for _ in 0..500 {
            log.write_all(&line).unwrap();
            log.write_all(b"\n").unwrap();
        }
        drop(log);
        let earlier = dir.join("victory-nvidia-play-x.1.log");
        let (now, before) = (std::fs::metadata(&path).unwrap().len(), std::fs::metadata(&earlier).unwrap().len());
        assert!(now <= 1000 && before <= 1000, "{now} {before}");
        assert!(now > 0 && before > 0);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn queued_lines_deliver_and_full_queues_count_drops_without_blocking() {
        let (queue, rx) = std::sync::mpsc::sync_channel::<(To, Vec<u8>)>(1);
        let writer = Queued { to: To::Console, queue };
        {
            let mut w = writer.make_writer();
            w.write_all(b"first").unwrap();
        }
        let before = DROPPED.load(Ordering::Relaxed);
        {
            let mut w = writer.make_writer();
            w.write_all(b"dropped").unwrap();
        }
        assert!(DROPPED.load(Ordering::Relaxed) > before);
        let (to, bytes) = rx.recv().unwrap();
        assert_eq!(to, To::Console);
        assert_eq!(bytes, b"first");
    }
}
