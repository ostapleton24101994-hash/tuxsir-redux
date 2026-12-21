//! "A new version is out": asks GitHub, at start and once a day, for its releases and
//! says so when one is newer than this app. It only tells you: nothing is
//! downloaded or installed. Can be turned off in Settings.

use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use semver::Version;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::{data_dir, err, AppState, Res};

const RELEASES: &str = "https://api.github.com/repos/owens2410/tuxsir-redux/releases?per_page=20";
const RELEASE_PAGE: &str = "https://github.com/owens2410/tuxsir-redux/releases/tag/";
const DAY: i64 = 24 * 60 * 60;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Update {
    pub version: String,
    /// The release's page on GitHub.
    pub url: String,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    #[serde(default)]
    draft: bool,
}

/// The newest release after `current`. Someone on a finished version isn't
/// offered alphas; someone on an alpha is offered everything.
fn newest(current: &str, releases: &[Release]) -> Option<Update> {
    let cur = Version::parse(current).ok()?;
    releases
        .iter()
        .filter(|r| !r.draft)
        .filter_map(|r| Some((Version::parse(r.tag_name.strip_prefix('v')?).ok()?, r)))
        .filter(|(v, _)| *v > cur && (v.pre.is_empty() || !cur.pre.is_empty()))
        .max_by(|a, b| a.0.cmp(&b.0))
        // The address is built from the version, never taken from the answer.
        .map(|(v, _)| Update { url: format!("{RELEASE_PAGE}v{v}"), version: v.to_string() })
}

fn off_path() -> PathBuf {
    data_dir().join(".update-check-off")
}
/// When we last looked (seconds since 1970), and the version last notified.
fn seen_path() -> PathBuf {
    data_dir().join(".update-seen")
}

pub fn auto() -> bool {
    !off_path().exists()
}

pub fn set_auto(on: bool) -> Res<()> {
    if on {
        let _ = fs::remove_file(off_path());
        return Ok(());
    }
    fs::create_dir_all(data_dir()).map_err(err)?;
    fs::write(off_path(), "").map_err(err)
}

fn seen() -> (i64, String) {
    let t = fs::read_to_string(seen_path()).unwrap_or_default();
    let mut l = t.lines();
    (l.next().and_then(|x| x.parse().ok()).unwrap_or(0), l.next().unwrap_or("").to_string())
}

fn set_seen(at: i64, version: &str) {
    let _ = fs::create_dir_all(data_dir());
    let _ = fs::write(seen_path(), format!("{at}\n{version}\n"));
}

fn fetch() -> Res<Vec<Release>> {
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(20))).build().into();
    let text = agent
        .get(RELEASES)
        .header("User-Agent", "tuxsir-redux")
        .header("Accept", "application/vnd.github+json")
        .call()
        .and_then(|mut r| r.body_mut().read_to_string())
        .map_err(|e| format!("couldn't reach GitHub: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("unexpected answer from GitHub: {e}"))
}

/// Ask GitHub now, and tell the window the result.
pub fn check(app: &AppHandle) -> Res<Option<Update>> {
    let releases = fetch()?;
    let found = newest(env!("CARGO_PKG_VERSION"), &releases);
    if let Ok(mut u) = app.state::<AppState>().update.lock() {
        *u = found.clone();
    }
    let _ = app.emit("update", &found);
    Ok(found)
}

/// One notification per new version, with a button that opens its page.
fn notify(u: &Update) {
    let u = u.clone();
    std::thread::spawn(move || {
        let shown = notify_rust::Notification::new()
            .appname("TuxSir Redux")
            .summary(&format!("TuxSir Redux {} is out", u.version))
            .body(concat!("You have ", env!("CARGO_PKG_VERSION"), "."))
            .icon("tuxsir-redux")
            .action("default", "Open download page")
            .action("open", "Open download page")
            .show();
        if let Ok(n) = shown {
            n.wait_for_action(|a| {
                if a == "default" || a == "open" {
                    let _ = tauri_plugin_opener::open_url(&u.url, None::<&str>);
                }
            });
        }
    });
}

/// A minute after starting, then whenever a day has passed since the last look.
pub fn daily_loop(app: AppHandle) {
    std::thread::sleep(Duration::from_secs(60));
    // The first look after a start always happens, so the window can show it.
    let mut first = true;
    loop {
        let (last, told) = seen();
        let now = chrono::Local::now().timestamp();
        if auto() && (first || now - last >= DAY || now < last) {
            if let Ok(found) = check(&app) {
                first = false;
                match found {
                    Some(u) if u.version != told => {
                        set_seen(now, &u.version);
                        notify(&u);
                    }
                    _ => set_seen(now, &told),
                }
            }
        }
        std::thread::sleep(Duration::from_secs(30 * 60));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rel(tag: &str, draft: bool) -> Release {
        Release { tag_name: tag.into(), draft }
    }

    #[test]
    fn finds_only_newer_public_releases() {
        let all = [rel("v0.3.1-alpha", false), rel("v0.3.2-alpha", false), rel("v0.4.0-alpha", true), rel("nonsense", false)];
        let u = newest("0.3.1-alpha", &all).unwrap();
        assert_eq!(u.version, "0.3.2-alpha");
        assert_eq!(u.url, "https://github.com/owens2410/tuxsir-redux/releases/tag/v0.3.2-alpha");
        assert_eq!(newest("0.3.2-alpha", &all), None);
        // Numbers, not text: 0.3.10 is newer than 0.3.9.
        assert_eq!(newest("0.3.9-alpha", &[rel("v0.3.10-alpha", false)]).unwrap().version, "0.3.10-alpha");
    }

    /// Needs the internet: cargo test -p tuxsir-redux -- --ignored
    #[test]
    #[ignore]
    fn github_answers() {
        assert!(newest("0.1.0-alpha", &fetch().unwrap()).is_some());
    }

    #[test]
    fn finished_versions_are_not_offered_alphas() {
        let all = [rel("v1.1.0-alpha", false), rel("v1.0.1", false)];
        assert_eq!(newest("1.0.0", &all).unwrap().version, "1.0.1");
        assert_eq!(newest("1.0.1-alpha", &[rel("v1.0.1", false)]).unwrap().version, "1.0.1");
    }
}
