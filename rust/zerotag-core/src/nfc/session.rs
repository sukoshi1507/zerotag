// SPDX-License-Identifier: MIT
//! Runs the NTAG215 emulation on a worker thread so a UI can show live counters, and hands back the final image
//! so the caller can store what the reader wrote (port of emulation_session.cpp).

use super::chip::{Bus, Chip, FailKind};
use super::emulation::{EmulationOptions, EmulationStats};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// The snapshot is plain data: a panic while holding the lock leaves it consistent, so poisoning is ignored.
fn lock(m: &Mutex<Snapshot>) -> std::sync::MutexGuard<'_, Snapshot> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub type Image = [u8; 540];
pub type RotateUid = Box<dyn FnMut(&mut Image) -> bool + Send>;
pub type LogFn = Box<dyn FnMut(&str) + Send>;

#[derive(Debug, Clone)]
pub struct SessionResult {
    /// `Some(reason)` when the emulation could not run.
    pub error: Option<String>,
    /// What to do about `error` (meaningful when it is set).
    pub error_kind: FailKind,
    /// The reader wrote to the tag (or the UID was rotated).
    pub changed: bool,
    /// Final content (equal to the initial one when not `changed`).
    pub image: Image,
}

struct Snapshot {
    image: Image,
    dirty: bool,
    last_change: Instant,
}

pub struct EmulationSession<B: Bus + Send + 'static> {
    stats: Arc<EmulationStats>,
    stop: Arc<AtomicBool>,
    running: Arc<AtomicBool>,
    snapshot: Arc<Mutex<Snapshot>>,
    initial: Image,
    worker: Option<JoinHandle<(Chip<B>, SessionResult)>>,
}

impl<B: Bus + Send + 'static> EmulationSession<B> {
    /// Takes the chip for the duration of the session; `finish` gives it back.
    /// `seconds == 0`: run until `request_stop`. `rotate_uid` is called after each read session.
    pub fn start(
        mut chip: Chip<B>,
        image: &Image,
        seconds: u64,
        rotate_uid: Option<RotateUid>,
        log: Option<LogFn>,
    ) -> Self {
        let stats = Arc::new(EmulationStats::default());
        let stop = Arc::new(AtomicBool::new(false));
        let running = Arc::new(AtomicBool::new(true));
        let snapshot = Arc::new(Mutex::new(Snapshot { image: *image, dirty: false, last_change: Instant::now() }));
        let initial = *image;
        let mut work = *image;
        let worker = {
            let (stats, stop, running, snapshot) = (stats.clone(), stop.clone(), running.clone(), snapshot.clone());
            std::thread::spawn(move || {
                let on_change: Box<dyn FnMut(&Image) + Send> = {
                    let snapshot = snapshot.clone();
                    Box::new(move |data: &Image| {
                        let mut s = lock(&snapshot);
                        s.image = *data;
                        s.dirty = true;
                        s.last_change = Instant::now();
                    })
                };
                let options = EmulationOptions {
                    log: log.map(|l| l as Box<dyn FnMut(&str)>),
                    stop: Some(Box::new(move || stop.load(Relaxed))),
                    stats: Some(stats),
                    rotate_uid: rotate_uid.map(|f| f as Box<dyn FnMut(&mut Image) -> bool>),
                    on_change: Some(on_change),
                };
                let outcome = chip.emulate_ntag215(&mut work, seconds, options);
                running.store(false, Relaxed);
                let (error, error_kind) = match outcome {
                    Ok(()) => (None, FailKind::Other),
                    Err(e) => (Some(e.message), e.kind),
                };
                let result = SessionResult { error, error_kind, changed: work != initial, image: work };
                (chip, result)
            })
        };
        Self { stats, stop, running, snapshot, initial: *image, worker: Some(worker) }
    }

    pub fn request_stop(&self) {
        self.stop.store(true, Relaxed);
    }

    pub fn running(&self) -> bool {
        self.running.load(Relaxed)
    }

    pub fn stats(&self) -> &EmulationStats {
        &self.stats
    }

    /// Autosave support: `Some(image)` once when the tag changed (a write or a UID rotation) and nothing changed
    /// for `quiet` (the reader is done with its burst of writes).
    pub fn poll_autosave(&self, quiet: Duration) -> Option<Image> {
        let mut s = lock(&self.snapshot);
        if !s.dirty || s.last_change.elapsed() < quiet {
            return None;
        }
        s.dirty = false;
        Some(s.image)
    }

    /// The image as the reader currently sees it (UID included).
    pub fn current_image(&self) -> Image {
        lock(&self.snapshot).image
    }

    /// Waits for the worker to end (after `request_stop` or the timeout); returns the chip and the outcome.
    /// `None` for the chip when the worker panicked (the chip is lost with it); the result then carries the
    /// last image the reader saw, `changed` when it differs from the start, and an error.
    pub fn finish(mut self) -> (Option<Chip<B>>, SessionResult) {
        match self.worker.take().expect("finish consumes the session").join() {
            Ok((chip, result)) => (Some(chip), result),
            Err(_) => {
                let image = lock(&self.snapshot).image;
                (
                    None,
                    SessionResult {
                        error: Some("emulation thread panicked".into()),
                        error_kind: FailKind::Other,
                        changed: image != self.initial,
                        image,
                    },
                )
            }
        }
    }
}

impl<B: Bus + Send + 'static> Drop for EmulationSession<B> {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
        if let Some(w) = self.worker.take() {
            let _ = w.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::chip::mock::MockBus;
    use super::super::regs::REG_IC_IDENTITY;
    use super::*;

    fn chip() -> Chip<MockBus> {
        let mut bus = MockBus::default();
        bus.regs[REG_IC_IDENTITY as usize] = 0x2A;
        Chip::open(bus, None).unwrap()
    }

    fn wait_ended(s: &EmulationSession<MockBus>) {
        let t = Instant::now();
        while s.running() && t.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn start_stop_finish_returns_the_chip_and_the_image() {
        let image = [7u8; 540];
        let s = EmulationSession::start(chip(), &image, 0, None, None);
        s.request_stop();
        let (chip, result) = s.finish();
        assert!(chip.is_some());
        assert!(!result.changed || result.error.is_none());
        if result.error.is_none() {
            assert_eq!(result.image, image);
        }
    }

    #[test]
    fn autosave_waits_for_quiet_and_fires_once() {
        let image = [1u8; 540];
        let s = EmulationSession::start(chip(), &image, 0, None, None);
        assert_eq!(s.poll_autosave(Duration::ZERO), None, "nothing changed yet");
        {
            let mut snap = lock(&s.snapshot);
            snap.image[10] = 9;
            snap.dirty = true;
            snap.last_change = Instant::now();
        }
        assert_eq!(s.poll_autosave(Duration::from_secs(60)), None, "still inside the burst");
        let got = s.poll_autosave(Duration::ZERO).expect("quiet: the image is handed out");
        assert_eq!(got[10], 9);
        assert_eq!(s.current_image()[10], 9);
        assert_eq!(s.poll_autosave(Duration::ZERO), None, "only once");
        s.request_stop();
        let _ = s.finish();
    }

    #[test]
    fn a_panicking_worker_does_not_take_the_caller_down() {
        let image = [3u8; 540];
        let log: LogFn = Box::new(|_| panic!("boom"));
        let s = EmulationSession::start(chip(), &image, 0, None, Some(log));
        wait_ended(&s);
        s.request_stop();
        let (chip, result) = s.finish();
        // Depending on whether the mock chip reaches the first log line the worker panics or ends with an error;
        // either way the caller gets a result instead of a panic.
        if chip.is_none() {
            assert!(result.error.as_deref().unwrap().contains("panicked"));
        }
        assert_eq!(result.image, image);
    }
}
