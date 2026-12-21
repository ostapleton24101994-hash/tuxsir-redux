//! Controller health page: runs tuxsir-core's check on its own read-only
//! handle, and keeps each finished check in ~/Documents/TuxSir/health.json so
//! the page can show whether drift is creeping in.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::State;
use tuxsir_core::device::{Connection, Listener};
use tuxsir_core::health::{Check, Progress, Report, Step};

use crate::{data_dir, err, stamp, AppState, Res};

/// Finished checks kept for each controller.
const KEEP: usize = 200;
/// No reports for this long: tell the user, and reopen the device.
const QUIET: Duration = Duration::from_millis(1500);

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Past {
    /// Local time, "2026-12-21 23:20".
    pub when: String,
    #[serde(flatten)]
    pub report: Report,
}
type All = BTreeMap<String, Vec<Past>>;

struct Shared {
    check: Check,
    last: Instant,
    /// Why it stopped, if it did.
    failed: Option<String>,
}

/// A check in progress. Dropping it stops the reading.
pub struct Running {
    shared: Arc<Mutex<Shared>>,
    stop: Arc<AtomicBool>,
    pad: String,
    saved: bool,
}
impl Drop for Running {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

#[derive(Serialize)]
pub struct Now {
    #[serde(flatten)]
    progress: Progress,
    /// Nothing is coming from the pad.
    quiet: bool,
    /// Only once the check is finished.
    report: Option<Report>,
}

fn listen(mut l: Listener, shared: Arc<Mutex<Shared>>, stop: Arc<AtomicBool>) {
    let start = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        let got = l.next(Duration::from_millis(200));
        let Ok(mut s) = shared.lock() else { return };
        match got {
            Ok(Some(i)) => {
                s.check.add(&i, start.elapsed());
                s.last = Instant::now();
                if s.check.step() == Step::Done {
                    return;
                }
            }
            // A quiet stream sometimes comes back after reopening.
            Ok(None) if s.last.elapsed() > QUIET => {
                if let Ok(new) = Listener::open() {
                    l = new;
                }
            }
            Ok(None) => {}
            Err(e) => {
                s.failed = Some(e.to_string());
                return;
            }
        }
    }
}

/// Start a check, replacing any that's running. Only listens to the pad.
#[tauri::command]
pub fn health_start(state: State<AppState>) -> Res<()> {
    let pad = state.session.lock().map_err(err)?.as_ref().ok_or("No controller connected.")?.info.pad.id.clone();
    let l = Listener::open().map_err(err)?;
    let shared = Arc::new(Mutex::new(Shared { check: Check::new(l.connection == Connection::WiredXInput), last: Instant::now(), failed: None }));
    let stop = Arc::new(AtomicBool::new(false));
    let (a, b) = (shared.clone(), stop.clone());
    std::thread::spawn(move || listen(l, a, b));
    *state.health.lock().map_err(err)? = Some(Running { shared, stop, pad, saved: false });
    Ok(())
}

#[tauri::command]
pub fn health_stop(state: State<AppState>) {
    if let Ok(mut h) = state.health.lock() {
        *h = None;
    }
}

/// Move on to the next step without finishing this one.
#[tauri::command]
pub fn health_skip(state: State<AppState>) -> Res<()> {
    let h = state.health.lock().map_err(err)?;
    h.as_ref().ok_or("no check is running")?.shared.lock().map_err(err)?.check.skip();
    Ok(())
}

/// How far the check has got. The first time it's finished, it's also saved.
#[tauri::command]
pub fn health_state(state: State<AppState>) -> Res<Now> {
    let mut h = state.health.lock().map_err(err)?;
    let run = h.as_mut().ok_or("no check is running")?;
    let now = {
        let s = run.shared.lock().map_err(err)?;
        if let Some(e) = &s.failed {
            return Err(format!("Lost the controller ({e}). Is it still connected and in XInput mode?"));
        }
        let progress = s.check.progress();
        let done = progress.step == Step::Done;
        Now { quiet: !done && s.last.elapsed() > QUIET, report: done.then(|| s.check.report()), progress }
    };
    if let (Some(r), false) = (&now.report, run.saved) {
        run.saved = true;
        // The result still shows if it can't be saved; it just isn't kept.
        if let Err(e) = remember(&run.pad, r) {
            eprintln!("health.json: {e}");
        }
    }
    Ok(now)
}

fn path() -> PathBuf {
    data_dir().join("health.json")
}

fn load() -> All {
    let Ok(text) = fs::read_to_string(path()) else { return All::new() };
    serde_json::from_str(&text).unwrap_or_else(|_| {
        // Unreadable (edited by hand?): keep it aside instead of overwriting it.
        let _ = fs::rename(path(), data_dir().join("health.json.bad"));
        All::new()
    })
}

/// Add a check to a pad's history, without the parts only the drawings need.
/// One without an undisturbed rest says nothing about drift, so it isn't kept.
fn add(all: &mut All, pad: &str, when: String, r: &Report) -> bool {
    if !r.left.steady || !r.right.steady {
        return false;
    }
    let mut report = r.clone();
    for s in [&mut report.left, &mut report.right] {
        s.spots.clear();
        s.edge.clear();
    }
    let list = all.entry(pad.into()).or_default();
    list.push(Past { when, report });
    if list.len() > KEEP {
        list.drain(..list.len() - KEEP);
    }
    true
}

fn remember(pad: &str, r: &Report) -> Res<()> {
    let mut all = load();
    if !add(&mut all, pad, chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(), r) {
        return Ok(());
    }
    fs::create_dir_all(data_dir()).map_err(err)?;
    fs::write(path(), serde_json::to_string_pretty(&all).map_err(err)?).map_err(err)
}

/// Earlier checks of the connected controller, oldest first.
#[tauri::command]
pub fn health_history(state: State<AppState>) -> Res<Vec<Past>> {
    let id = state.session.lock().map_err(err)?.as_ref().map(|s| s.info.pad.id.clone());
    Ok(id.and_then(|id| load().remove(&id)).unwrap_or_default())
}

/// Save the results as a text file. Returns where.
#[tauri::command]
pub fn health_save_report(text: String) -> Res<String> {
    let dir = data_dir().join("reports");
    fs::create_dir_all(&dir).map_err(err)?;
    let f = dir.join(format!("health-{}.txt", stamp()));
    fs::write(&f, text).map_err(err)?;
    Ok(f.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tuxsir_core::health::StickResult;

    #[test]
    fn history_keeps_only_good_checks_and_survives_saving() {
        let stick = |steady| StickResult { offset: 6.3, steady, spots: vec![(0, -8)], edge: vec![Some(1.0)], ..Default::default() };
        let good = Report { left: stick(true), right: stick(true), rate: Some(1000.0), ..Default::default() };
        let mut all = All::new();
        assert!(!add(&mut all, "pad-1", "a".into(), &Report { left: stick(false), ..good.clone() }));
        for n in 0..KEEP + 5 {
            assert!(add(&mut all, "pad-1", n.to_string(), &good));
        }
        let back: All = serde_json::from_str(&serde_json::to_string(&all).unwrap()).unwrap();
        assert_eq!(back, all);
        let l = &back["pad-1"];
        assert_eq!((l.len(), l[0].when.as_str()), (KEEP, "5"));
        assert!(l[0].report.right.spots.is_empty() && l[0].report.right.edge.is_empty());
        assert_eq!(l[0].report.right.offset, 6.3);
    }
}
