//! TuxSir Redux desktop app: Tauri commands on top of tuxsir-core, plus the
//! KDE tray icon (ksni), close-to-tray and autostart.

mod controllers;
mod diagnostics;
mod health;
mod install;
mod presets;
mod update;

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Manager, State, WindowEvent};
use tuxsir_core::battery;
use tuxsir_core::backup::Backup;
use tuxsir_core::device::{self, Hidraw, Pad};
use tuxsir_core::protocol::{self, Record};
use tuxsir_core::{settings, FileInfo, SettingsFile};

// ------------------------------------------------------------------ state

struct Session {
    pad: Pad<Hidraw>,
    info: Info,
    cache: HashMap<Record, Vec<u8>>,
    /// When the last live input report arrived (to notice a quiet stream).
    last_input: std::time::Instant,
}

#[derive(Default)]
struct AppState {
    session: Mutex<Option<Session>>,
    battery: Mutex<BatteryWatch>,
    /// A newer version of the app, once the update check has found one.
    update: Mutex<Option<update::Update>>,
    /// The controller health check, while its page is open.
    health: Mutex<Option<health::Running>>,
}

/// What the window and the tray show. `level` is None when unknown
/// (no controller, or no input stream to read it from).
#[derive(Serialize, Clone, Default, PartialEq)]
struct Battery {
    level: Option<u8>,
    charging: bool,
    /// "about 8 hours", on battery and once enough has been seen.
    left: Option<String>,
}

#[derive(Default)]
struct BatteryWatch {
    now: Battery,
    seen: Option<std::time::Instant>,
    /// Lowest low-battery threshold already notified (reset when charging).
    warned: Option<u8>,
    /// How fast the connected pad (by its id) uses its battery.
    meter: Option<(String, battery::Meter)>,
}

/// Battery and charging come with every input report (bytes 36 and 35).
fn note_battery(state: &AppState, i: &protocol::Input) {
    if let Ok(mut b) = state.battery.lock() {
        b.now.level = Some(i.battery);
        b.now.charging = i.charging;
        b.seen = Some(std::time::Instant::now());
    }
}

#[derive(Serialize, Clone)]
struct Info {
    connected: bool,
    connection: String,
    firmware: String,
    dongle_firmware: Option<String>,
    tested: bool,
    active_profile: u8,
    device: String,
    first_backup: Option<String>,
    pad: PadInfo,
}

/// Which controller this is, and what it's called.
#[derive(Serialize, Clone)]
struct PadInfo {
    /// Hashed code, the same on the cable and through the dongle.
    id: String,
    model: &'static str,
    /// The colours this model comes in.
    colours: &'static [&'static str],
    #[serde(flatten)]
    entry: controllers::Controller,
}

type Res<T> = Result<T, String>;

/// TUXSIR_READONLY=1: connect and read, but refuse every write.
fn read_only() -> Res<()> {
    if std::env::var_os("TUXSIR_READONLY").is_some() {
        Err("read-only mode: changes aren't sent to the controller".into())
    } else {
        Ok(())
    }
}

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

fn data_dir() -> PathBuf {
    dirs::document_dir().or_else(dirs::home_dir).unwrap_or_else(|| PathBuf::from(".")).join("TuxSir")
}
fn backup_dir() -> PathBuf {
    data_dir().join("backups")
}
fn library_dir() -> PathBuf {
    data_dir().join("library")
}
fn stamp() -> String {
    chrono::Local::now().format("%Y%m%d-%H%M%S").to_string()
}

fn record(s: &str) -> Res<Record> {
    Record::parse(s).ok_or_else(|| format!("unknown record {s}"))
}

fn with_session<T>(state: &State<AppState>, f: impl FnOnce(&mut Session) -> Res<T>) -> Res<T> {
    let mut g = state.session.lock().unwrap();
    let s = g.as_mut().ok_or("controller not connected")?;
    let r = f(s);
    if let Err(e) = &r {
        // A lost device means the session is gone; make the UI reconnect.
        if e.contains("No such device") || e.contains("os error 19") || e.contains("didn't answer") {
            *g = None;
        }
    }
    r
}

/// Read every record and save them; returns a CLI-style report.
fn take_full_backup(s: &mut Session, file: &PathBuf) -> Res<Vec<String>> {
    let mut log = vec![format!("Backing up the controller (firmware {})", s.info.firmware)];
    let mut recs = Vec::new();
    for r in Record::all() {
        let b = s.pad.read(r).map_err(err)?;
        log.push(format!("  read {:<9} {} bytes", r.name(), b.len()));
        s.cache.insert(r, b.clone());
        recs.push((r, b));
    }
    let b = Backup::new(chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(), s.info.firmware.clone(), &recs)
        .from_pad(s.info.pad.id.clone(), Some(s.info.pad.entry.name.clone()));
    fs::create_dir_all(file.parent().unwrap()).map_err(err)?;
    fs::write(file, b.to_toml()).map_err(err)?;
    log.push(format!("Saved to {}", file.display()));
    log.push("Done.".into());
    Ok(log)
}

/// Keep a copy of settings about to be overwritten, as a normal backup file
/// holding just those records. `what` ends up in the file name.
fn save_before(s: &Session, what: &str, recs: &[(Record, Vec<u8>)]) -> Res<PathBuf> {
    let f = backup_dir().join(format!("before-{what}-{}.toml", stamp()));
    let b = Backup::new(chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(), s.info.firmware.clone(), recs)
        .from_pad(s.info.pad.id.clone(), Some(s.info.pad.entry.name.clone()));
    fs::create_dir_all(backup_dir()).map_err(err)?;
    fs::write(&f, b.to_toml()).map_err(err)?;
    Ok(f)
}

fn to_json(v: &toml::Value) -> Res<serde_json::Value> {
    serde_json::to_value(v).map_err(err)
}
fn from_json(v: serde_json::Value) -> Res<toml::Value> {
    serde_json::from_value(v).map_err(err)
}

// ------------------------------------------------------------------ commands

/// Is the controller plugged in (no packets sent: just looks for the device)?
#[tauri::command]
fn present() -> bool {
    // TUXSIR_DEMO=1: never touch the controller (UI previews with sample data).
    std::env::var_os("TUXSIR_DEMO").is_none() && device::find().is_some()
}

/// Open the controller, read firmware + active profile. Makes a full backup
/// the first time it sees each controller (safety net for live writes).
#[tauri::command]
fn connect(state: State<AppState>) -> Res<Info> {
    if std::env::var_os("TUXSIR_DEMO").is_some() {
        return Err("demo mode: not using the controller".into());
    }
    let mut g = state.session.lock().unwrap();
    if let Some(s) = g.as_ref() {
        return Ok(s.info.clone());
    }
    let hid = Hidraw::open().map_err(err)?;
    let connection = hid.connection.to_string();
    let device = hid.path.display().to_string();
    let (id, model) = (hid.identity(), hid.model);
    let mut pad = Pad::new(hid);
    let (firmware, dongle_firmware) = pad.firmware().map_err(err)?;
    let active_profile = pad.active_profile().map_err(err)?;
    let tested = model.tested(&firmware);
    let new_pad = !controllers::known(&id);
    let backup_file = backup_dir().join(format!("first-backup-{}.toml", stamp()));
    let entry = if new_pad {
        // Remembered only once its backup is safely saved, below.
        controllers::Controller { name: model.name.into(), ..Default::default() }
    } else {
        controllers::get_or_add(&id, model.name)?
    };
    let pad_info = PadInfo { id: id.clone(), model: model.name, colours: model.colours, entry };
    let info = Info { connected: true, connection, firmware, dongle_firmware, tested, active_profile, device, first_backup: None, pad: pad_info };
    let mut s = Session { pad, info, cache: HashMap::new(), last_input: std::time::Instant::now() };
    if new_pad {
        take_full_backup(&mut s, &backup_file)?;
        s.info.first_backup = Some(backup_file.display().to_string());
        s.info.pad.entry = controllers::get_or_add(&id, model.name)?;
    }
    let info = s.info.clone();
    *g = Some(s);
    Ok(info)
}

/// Name the connected pad: a colour ("" = none) and a typed name ("" = make
/// one from the model and colour). Both empty is what "Skip" sends.
#[tauri::command]
fn name_controller(state: State<AppState>, colour: String, name: String) -> Res<PadInfo> {
    with_session(&state, |s| {
        let p = &mut s.info.pad;
        if !colour.is_empty() && !p.colours.contains(&colour.as_str()) {
            return Err(format!("no such colour: {colour}"));
        }
        p.entry = controllers::set(&p.id, p.model, &colour, &name)?;
        Ok(p.clone())
    })
}

#[tauri::command]
fn disconnect(state: State<AppState>) {
    *state.session.lock().unwrap() = None;
}

/// Read a record ("2", "shift", "lights"...) and return its settings.
#[tauri::command]
fn load(state: State<AppState>, rec: String) -> Res<serde_json::Value> {
    let r = record(&rec)?;
    with_session(&state, |s| {
        let b = s.pad.read(r).map_err(err)?;
        let v = tuxsir_core::decode(r, &b).map_err(err)?;
        s.cache.insert(r, b);
        to_json(&v)
    })
}

#[derive(Serialize)]
struct Change {
    path: String,
    old: Option<serde_json::Value>,
    new: Option<serde_json::Value>,
    confirmed: bool,
}

#[derive(Serialize)]
struct Applied {
    changes: Vec<Change>,
    packets: usize,
}

/// Write the settings for one record: only the bytes that differ, then read
/// back to check. Refuses unconfirmed settings unless allowed.
#[tauri::command]
fn apply(state: State<AppState>, rec: String, settings_json: serde_json::Value, allow_guessed: bool) -> Res<Applied> {
    read_only()?;
    let r = record(&rec)?;
    let new_v = from_json(settings_json)?;
    with_session(&state, |s| apply_to(s, r, &new_v, allow_guessed))
}

fn apply_to(s: &mut Session, r: Record, new_v: &toml::Value, allow_guessed: bool) -> Res<Applied> {
    let old = match s.cache.get(&r) {
        Some(b) => b.clone(),
        None => s.pad.read(r).map_err(err)?,
    };
    let new = tuxsir_core::encode(r, &old, new_v).map_err(err)?;
    let ch = settings::changes(&tuxsir_core::decode(r, &old).map_err(err)?, &tuxsir_core::decode(r, &new).map_err(err)?);
    if !allow_guessed {
        if let Some(c) = ch.iter().find(|c| !c.confirmed) {
            return Err(format!("'{}' isn't confirmed yet. Turn on 'Allow unconfirmed settings' to change it.", c.path));
        }
    }
    let writes = protocol::diff(r, &old, &new);
    let packets = writes.iter().map(|w| w.packets().len()).sum();
    for w in &writes {
        s.pad.write(w).map_err(err)?;
    }
    if !writes.is_empty() {
        let check = s.pad.read(r).map_err(err)?;
        if check != new {
            s.cache.insert(r, check);
            return Err("The controller didn't keep that change (read-back differs). Reloaded its real settings.".into());
        }
    }
    s.cache.insert(r, new);
    let changes = ch
        .into_iter()
        .map(|c| Change {
            path: c.path,
            old: c.old.as_ref().and_then(|v| to_json(v).ok()),
            new: c.new.as_ref().and_then(|v| to_json(v).ok()),
            confirmed: c.confirmed,
        })
        .collect();
    Ok(Applied { changes, packets })
}

/// Replace a whole record, keeping a copy of what was there first (when
/// anything would change). Returns the copy's path.
fn replace_record(s: &mut Session, r: Record, new_v: &toml::Value, allow_guessed: bool, what: &str) -> Res<Option<String>> {
    let have = s.pad.read(r).map_err(err)?;
    s.cache.insert(r, have.clone());
    let saved = if tuxsir_core::encode(r, &have, new_v).map_err(err)? != have {
        Some(save_before(s, what, &[(r, have)])?.display().to_string())
    } else {
        None
    };
    apply_to(s, r, new_v, allow_guessed)?;
    Ok(saved)
}

/// Copy every setting of one onboard profile over another one.
#[tauri::command]
fn copy_profile(state: State<AppState>, from: u8, to: u8, allow_guessed: bool) -> Res<Option<String>> {
    read_only()?;
    if !(1..=4).contains(&from) || !(1..=4).contains(&to) || from == to {
        return Err("pick two different profiles, 1-4".into());
    }
    with_session(&state, |s| {
        let src = s.pad.read(Record::Profile(from)).map_err(err)?;
        let v = tuxsir_core::decode(Record::Profile(from), &src).map_err(err)?;
        replace_record(s, Record::Profile(to), &v, allow_guessed, &format!("copy-to-profile{to}"))
    })
}

/// Live stick/trigger positions (read-only: just reads the pad's input stream).
#[tauri::command]
fn input_state(state: State<AppState>) -> Option<protocol::Input> {
    let mut g = state.session.lock().ok()?;
    let s = g.as_mut()?;
    match s.pad.input().ok().flatten() {
        Some(i) => {
            s.last_input = std::time::Instant::now();
            note_battery(&state, &i);
            Some(i)
        }
        None => {
            // Quiet for 2 s: reopen the device (recovers from a stalled stream).
            if s.last_input.elapsed() > std::time::Duration::from_secs(2) {
                if let Ok(h) = Hidraw::open() {
                    s.pad = Pad::new(h);
                }
                s.last_input = std::time::Instant::now();
            }
            None
        }
    }
}

const UDEV_RULE: &str = include_str!("../../../packaging/linux/70-tuxsir-redux.rules");
const UDEV_RULE_PATH: &str = "/etc/udev/rules.d/70-tuxsir-redux.rules";

/// The controller is plugged in but the app may not open it (no udev rule:
/// typically the AppImage, which can't install one).
#[tauri::command]
fn needs_access() -> bool {
    let Some((path, ..)) = device::find() else { return false };
    // TUXSIR_TEST_SETUP=1: pretend access is missing (to test the setup button).
    if std::env::var_os("TUXSIR_TEST_SETUP").is_some() && !std::env::temp_dir().join("tuxsir-setup-done").exists() {
        return true;
    }
    matches!(fs::OpenOptions::new().read(true).write(true).open(path), Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied)
}

/// Install the same udev rule the .deb/.rpm ship, via pkexec (the desktop's
/// password prompt), and apply it straight away.
#[tauri::command]
async fn setup_access() -> Res<()> {
    tauri::async_runtime::spawn_blocking(|| {
        let tmp = std::env::temp_dir().join(format!("tuxsir-redux-{}.rules", std::process::id()));
        fs::write(&tmp, UDEV_RULE).map_err(err)?;
        let out = std::process::Command::new("pkexec")
            .args(["/bin/sh", "-c", "install -m 0644 \"$1\" \"$2\" && udevadm control --reload-rules && udevadm trigger --subsystem-match=hidraw", "sh"])
            .arg(&tmp)
            .arg(UDEV_RULE_PATH)
            .output();
        let _ = fs::remove_file(&tmp);
        let out = out.map_err(|e| format!("couldn't run pkexec: {e}"))?;
        match out.status.code() {
            Some(0) => {
                if std::env::var_os("TUXSIR_TEST_SETUP").is_some() {
                    let _ = fs::write(std::env::temp_dir().join("tuxsir-setup-done"), "");
                }
                // udev applies the new permissions a moment after the trigger.
                std::thread::sleep(std::time::Duration::from_millis(1500));
                Ok(())
            }
            Some(126) | Some(127) => Err("cancelled (no password given)".into()),
            _ => Err(format!("setup failed: {}", String::from_utf8_lossy(&out.stderr).trim())),
        }
    })
    .await
    .map_err(err)?
}

#[tauri::command]
fn battery_state(state: State<AppState>) -> Battery {
    state.battery.lock().map(|b| b.now.clone()).unwrap_or_default()
}

// ------------------------------------------------------------------ on-pad changes

/// What a combo pressed on the controller changed, for the window.
#[derive(Serialize, Clone)]
struct PadChanged {
    /// New active profile, when it was switched on the pad.
    profile: Option<u8>,
    /// Records whose settings changed ("1"-"4", "shift", "lights").
    records: Vec<String>,
}

fn notify_profile_path() -> PathBuf {
    data_dir().join(".notify-profile-off")
}

/// Names for the four onboard profiles, kept on the PC (the pad has no field
/// for them): ~/Documents/TuxSir/profile-names.json, e.g. ["Racing", "", "", ""].
fn profile_names_path() -> PathBuf {
    data_dir().join("profile-names.json")
}

#[tauri::command]
fn profile_names_get() -> Vec<String> {
    let mut v: Vec<String> = fs::read_to_string(profile_names_path()).ok()
        .and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    v.resize(4, String::new());
    v
}

#[tauri::command]
fn profile_names_set(names: Vec<String>) -> Res<()> {
    let mut v: Vec<String> = names.into_iter().map(|n| n.trim().chars().take(24).collect()).collect();
    v.resize(4, String::new());
    fs::create_dir_all(data_dir()).map_err(err)?;
    fs::write(profile_names_path(), serde_json::to_string_pretty(&v).map_err(err)?).map_err(err)
}

/// "Profile 2: Racing", or "Profile 2" when it has no name.
fn profile_label(n: u8) -> String {
    match profile_names_get().get(n as usize - 1).filter(|s| !s.is_empty()) {
        Some(name) => format!("Profile {n}: {name}"),
        None => format!("Profile {n}"),
    }
}

#[tauri::command]
fn notify_profile_get() -> bool {
    !notify_profile_path().exists()
}

#[tauri::command]
fn notify_profile_set(on: bool) -> Res<()> {
    if on {
        let _ = fs::remove_file(notify_profile_path());
    } else {
        fs::create_dir_all(data_dir()).map_err(err)?;
        fs::write(notify_profile_path(), "").map_err(err)?;
    }
    Ok(())
}

/// Several times a second: collect the "this changed" notes the pad sends when
/// a combo is pressed on it (read-only). Once they stop coming (turbo-clear
/// sends a burst of 8), forget the cached copy of those records, ask which
/// profile is active if that changed (`0F 0B`, as GameSir Connect does), and
/// tell the window.
fn changes_loop(app: AppHandle) {
    use tauri::Emitter;
    let quiet = std::time::Duration::from_millis(350);
    let mut pending: Vec<protocol::Changed> = Vec::new();
    let mut last_note = std::time::Instant::now();
    loop {
        std::thread::sleep(std::time::Duration::from_millis(150));
        let state = app.state::<AppState>();
        let Ok(mut g) = state.session.lock() else { continue };
        let Some(s) = g.as_mut() else {
            pending.clear();
            continue;
        };
        if let Ok(c) = s.pad.changes() {
            if !c.is_empty() {
                pending.extend(c);
                last_note = std::time::Instant::now();
            }
        }
        if pending.is_empty() || last_note.elapsed() < quiet {
            continue;
        }
        let mut records: Vec<Record> = pending.iter().filter_map(|c| c.record()).collect();
        records.dedup();
        for r in &records {
            s.cache.remove(r);
        }
        let mut profile = None;
        if pending.iter().any(|c| c.rec == protocol::REC_ACTIVE_PROFILE) {
            if let Ok(n) = s.pad.active_profile() {
                s.info.active_profile = n;
                profile = Some(n);
            }
        }
        pending.clear();
        let mut names: Vec<String> = records.iter().map(|r| match r {
            Record::Profile(n) => n.to_string(),
            other => other.name(),
        }).collect();
        names.sort();
        names.dedup();
        drop(g);
        if let Some(n) = profile {
            if notify_profile_get() {
                let _ = notify_rust::Notification::new()
                    .summary(&profile_label(n))
                    .body("Switched on the controller")
                    .icon("tuxsir-redux")
                    .timeout(2500)
                    .show();
            }
        }
        let _ = app.emit("pad-changed", PadChanged { profile, records: names });
    }
}

// ------------------------------------------------------------------ wrong mode

/// The pad found in PlayStation or Switch mode, where it can't be configured.
#[derive(Serialize, Clone)]
struct WrongMode {
    /// "ps4" or "switch".
    mode: String,
    /// "cable" or "dongle".
    via: String,
    /// Sure it's a Cyclone 2 (not a real Sony / Nintendo pad).
    sure: bool,
}

/// Look (no packets) for the pad in PS4 or Switch mode. In those modes it uses
/// Sony's / Nintendo's IDs but gives itself away: its USB version is GameSir's
/// firmware version (e.g. 3.56 on the cable, 1.21 through the dongle), and in
/// Switch mode it calls itself "Gamepad" (a real Pro Controller doesn't).
#[tauri::command]
fn wrong_mode() -> Option<WrongMode> {
    if std::env::var_os("TUXSIR_DEMO").is_some() {
        return None;
    }
    if let Ok(m) = std::env::var("TUXSIR_TEST_WRONG_MODE") {
        return Some(WrongMode { mode: m, via: "cable".into(), sure: true });
    }
    if device::find().is_some() {
        return None;
    }
    let read = |d: &std::path::Path, f: &str| fs::read_to_string(d.join(f)).map(|s| s.trim().to_ascii_lowercase()).unwrap_or_default();
    // Version as the pad/dongle report it: "3.5.6" -> 0x0356.
    let gamesir_bcd = |bcd: &str| -> Option<&'static str> {
        let v = u16::from_str_radix(bcd, 16).ok()?;
        let (hi, lo) = (v >> 8, v & 0xff);
        // Pad firmware 3.x.y; dongle firmware 1.x.y. Genuine DS4 v2 is 1.00,
        // genuine Pro Controller 2.x.
        if hi == 3 { Some("cable") } else if hi == 1 && lo != 0 { Some("dongle") } else { None }
    };
    for e in fs::read_dir("/sys/bus/usb/devices").ok()?.flatten() {
        let d = e.path();
        let (vid, pid) = (read(&d, "idVendor"), read(&d, "idProduct"));
        let mode = match (vid.as_str(), pid.as_str()) {
            ("054c", "09cc") => "ps4",
            ("057e", "2009") => "switch",
            _ => continue,
        };
        let bcd = read(&d, "bcdDevice");
        let product = read(&d, "product");
        let via = gamesir_bcd(&bcd);
        let sure = via.is_some() || (mode == "switch" && product == "gamepad");
        return Some(WrongMode { mode: mode.into(), via: via.unwrap_or("cable").into(), sure });
    }
    None
}

/// What the connected pad is called, if that can be told without waiting.
fn pad_name(app: &AppHandle) -> Option<String> {
    app.state::<AppState>().session.try_lock().ok()?.as_ref().map(|s| s.info.pad.entry.name.clone())
}

const LOW_BATTERY: [u8; 2] = [10, 20];
fn low_battery_text(left: Option<&str>, pad: &str) -> String {
    let left = left.map(|l| format!("{}{} left. ", l[..1].to_uppercase(), &l[1..])).unwrap_or_default();
    format!("{left}Plug {pad} in to charge it.")
}

/// What's been learned about each pad's battery, by pad id.
type Drains = std::collections::BTreeMap<String, battery::Drain>;
fn drains_path() -> PathBuf {
    data_dir().join("battery.json")
}
fn drains() -> Drains {
    fs::read_to_string(drains_path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Work out how long the battery will last. `dongle`: not on the cable, where
/// a full battery says it isn't charging.
fn time_left(b: &mut BatteryWatch, pad: &str, dongle: bool) {
    let Some(level) = b.now.level else { return };
    let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs_f64();
    if b.meter.as_ref().is_none_or(|(id, _)| id != pad) {
        b.meter = Some((pad.into(), battery::Meter::new(drains().get(pad).copied().unwrap_or_default())));
    }
    let Some((_, m)) = &mut b.meter else { return };
    let on_battery = dongle && !b.now.charging;
    if m.note(level, on_battery, at) {
        let mut all = drains();
        all.insert(pad.into(), m.drain);
        let _ = fs::create_dir_all(data_dir());
        let _ = serde_json::to_string(&all).map(|t| fs::write(drains_path(), t));
    }
    b.now.left = if on_battery { m.hours(level).map(battery::words) } else { None };
}

/// Every 5 s: read the newest input report (passive, nothing is sent), update
/// the window and the tray, and notify once at 20% and once at 10%.
/// The pad stops sending live input (and with it the battery level) 2 s after
/// the last heartbeat, so send one a second while it's connected.
fn heartbeat_loop(app: AppHandle) {
    loop {
        if let Ok(mut g) = app.state::<AppState>().session.lock() {
            if let Some(s) = g.as_mut() {
                // Fails when the pad has just gone; the screen notices that by itself.
                let _ = s.pad.heartbeat();
            }
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

fn battery_loop(app: AppHandle) {
    let mut shown = Battery::default();
    loop {
        std::thread::sleep(std::time::Duration::from_secs(5));
        refresh_tray_colour(&app);
        let state = app.state::<AppState>();
        // The connected pad, and whether it's on the dongle.
        let connected = match state.session.lock() {
            Ok(mut g) => match g.as_mut() {
                Some(s) => {
                    if let Ok(Some(i)) = s.pad.input() {
                        s.last_input = std::time::Instant::now();
                        note_battery(&state, &i);
                    }
                    Some((s.info.pad.id.clone(), s.info.connection.contains("dongle")))
                }
                None => None,
            },
            Err(_) => None,
        };
        let mut warn = None;
        let now = {
            let Ok(mut b) = state.battery.lock() else { continue };
            let fresh = b.seen.is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(15));
            match connected {
                Some((pad, dongle)) if fresh => time_left(&mut b, &pad, dongle),
                _ => b.now = Battery::default(),
            }
            match (b.now.level, b.now.charging) {
                (Some(l), false) => {
                    if let Some(&t) = LOW_BATTERY.iter().find(|&&t| l <= t) {
                        if b.warned.is_none_or(|w| t < w) {
                            b.warned = Some(t);
                            warn = Some(l);
                        }
                    } else if l > 25 {
                        b.warned = None;
                    }
                }
                (Some(_), true) => b.warned = None,
                _ => {}
            }
            b.now.clone()
        };
        if let Some(l) = warn {
            let _ = notify_rust::Notification::new()
                .appname("TuxSir Redux")
                .summary(&format!("Controller battery low: {l}%"))
                .body(&low_battery_text(now.left.as_deref(), &pad_name(&app).unwrap_or_else(|| "it".into())))
                .icon("tuxsir-redux")
                .show();
        }
        if now != shown {
            shown = now.clone();
            use tauri::Emitter;
            let _ = app.emit("battery", &now);
            if let Some(h) = app.try_state::<Mutex<ksni::blocking::Handle<Tray>>>() {
                if let Ok(h) = h.lock() {
                    h.update(|_| {});
                }
            }
        }
    }
}

#[tauri::command]
fn switch_profile(state: State<AppState>, n: u8) -> Res<u8> {
    read_only()?;
    if !(1..=4).contains(&n) {
        return Err("profiles are 1-4".into());
    }
    with_session(&state, |s| {
        s.pad.set_active(Record::Profile(n)).map_err(err)?;
        let a = s.pad.active_profile().map_err(err)?;
        s.info.active_profile = a;
        Ok(a)
    })
}

#[tauri::command]
fn backup(state: State<AppState>) -> Res<Vec<String>> {
    let f = backup_dir().join(format!("backup-{}.toml", stamp()));
    with_session(&state, |s| take_full_backup(s, &f))
}

#[derive(Serialize)]
struct FileEntry {
    name: String,
    path: String,
    kind: String,
    modified: String,
    /// Firmware the file was made on ("" when unknown).
    firmware: String,
    /// The pad a backup came from: its code and name ("" when unknown).
    pad: String,
    pad_name: String,
}

/// What a file says about itself.
#[derive(Default)]
struct About {
    kind: String,
    firmware: String,
    pad: String,
    pad_name: String,
}

fn list(dir: PathBuf, about: impl Fn(&str) -> Option<About>) -> Vec<FileEntry> {
    let mut v: Vec<FileEntry> = fs::read_dir(dir)
        .map(|d| {
            d.flatten()
                .filter(|e| e.path().extension().is_some_and(|x| x == "toml"))
                .map(|e| {
                    let text = fs::read_to_string(e.path()).unwrap_or_default();
                    let modified = e
                        .metadata()
                        .and_then(|m| m.modified())
                        .map(|t| chrono::DateTime::<chrono::Local>::from(t).format("%Y-%m-%d %H:%M").to_string())
                        .unwrap_or_default();
                    let a = about(&text).unwrap_or_else(|| About { kind: "?".into(), ..Default::default() });
                    FileEntry { name: e.file_name().to_string_lossy().trim_end_matches(".toml").to_string(), path: e.path().display().to_string(), kind: a.kind, modified, firmware: a.firmware, pad: a.pad, pad_name: a.pad_name }
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by(|a, b| b.modified.cmp(&a.modified));
    v
}

#[tauri::command]
fn list_backups() -> Vec<FileEntry> {
    let pads = controllers::load();
    list(backup_dir(), |t| {
        let b = Backup::from_toml(t).ok()?;
        // "all", or what a partial one holds ("profile2", "lights").
        let all = b.records.len() == Record::all().len();
        let kind = if all { "all".into() } else { b.records.keys().cloned().collect::<Vec<_>>().join(", ") };
        let pad = b.controller.unwrap_or_default();
        // Its name now, or the one it had when the backup was made.
        let pad_name = pads.get(&pad).map(|c| c.name.clone()).or(b.controller_name).unwrap_or_default();
        Some(About { kind, firmware: b.firmware, pad, pad_name })
    })
}

#[tauri::command]
fn list_library() -> Vec<FileEntry> {
    list(library_dir(), |t| {
        let f = SettingsFile::from_toml(t).ok()?.tuxsir;
        Some(About { kind: f.kind, firmware: f.firmware, ..Default::default() })
    })
}

/// Restore a backup: writes only what differs, record by record, and checks.
/// Whatever it's about to overwrite is saved to a backup of its own first.
#[tauri::command]
fn restore(state: State<AppState>, path: String) -> Res<Vec<String>> {
    read_only()?;
    let b = Backup::from_toml(&fs::read_to_string(&path).map_err(err)?).map_err(err)?;
    // A CLI-style report, line by line, for the app to show.
    let mut log = vec![format!("Restoring {}", path.rsplit('/').next().unwrap_or(&path))];
    let res = with_session(&state, |s| {
        let mut todo = Vec::new();
        for (r, want) in b.records().map_err(err)? {
            todo.push((r, s.pad.read(r).map_err(err)?, want));
        }
        let differs: Vec<_> = todo.iter().filter(|(_, have, want)| have != want).map(|(r, have, _)| (*r, have.clone())).collect();
        if !differs.is_empty() {
            let f = save_before(s, "restore", &differs)?;
            log.push(format!("Current settings saved first, to {}", f.file_name().unwrap_or_default().to_string_lossy()));
        }
        for (r, have, want) in todo {
            let writes = protocol::diff(r, &have, &want);
            if writes.is_empty() {
                log.push(format!("{}: already identical.", r.name()));
                continue;
            }
            match (tuxsir_core::decode(r, &have), tuxsir_core::decode(r, &want)) {
                (Ok(o), Ok(n)) => {
                    let ch = settings::changes(&o, &n);
                    log.push(format!("Changes to {}:", r.name()));
                    for c in &ch {
                        let show = |v: &Option<toml::Value>| v.as_ref().map(|v| v.to_string()).unwrap_or_else(|| "(none)".into());
                        log.push(format!("  {}: {} -> {}", c.path, show(&c.old), show(&c.new)));
                    }
                    if ch.is_empty() {
                        log.push("  (bytes the app doesn't show by name)".into());
                    }
                }
                _ => log.push(format!("Changes to {}: (raw bytes)", r.name())),
            }
            for w in &writes {
                s.pad.write(w).map_err(err)?;
            }
            log.push(format!("  {} write(s) sent.", writes.len()));
            if s.pad.read(r).map_err(err)? != want {
                return Err(format!("{}: read-back doesn't match the backup", r.name()));
            }
            log.push(format!("  Checked: {} now matches the backup.", r.name()));
            s.cache.insert(r, want);
        }
        Ok(())
    });
    match res {
        Ok(()) => {
            log.push("Done.".into());
            Ok(log)
        }
        Err(e) => {
            log.push(format!("Stopped: {e}"));
            Err(log.join("\n"))
        }
    }
}

/// Save the current settings of a record to the config library.
#[tauri::command]
fn library_save(state: State<AppState>, rec: String, name: String) -> Res<String> {
    let r = record(&rec)?;
    let clean: String = name.chars().map(|c| if c.is_alphanumeric() || " -_".contains(c) { c } else { '_' }).collect();
    if clean.trim().is_empty() {
        return Err("give it a name".into());
    }
    let f = library_dir().join(format!("{}.toml", clean.trim()));
    with_session(&state, |s| {
        let b = s.pad.read(r).map_err(err)?;
        let file = SettingsFile {
            tuxsir: FileInfo { format: tuxsir_core::FILE_FORMAT, kind: SettingsFile::kind_of(r).into(), firmware: s.info.firmware.clone() },
            settings: tuxsir_core::decode(r, &b).map_err(err)?,
        };
        fs::create_dir_all(library_dir()).map_err(err)?;
        fs::write(&f, file.to_toml()).map_err(err)
    })?;
    Ok(f.display().to_string())
}

/// Load a library file onto the controller (into `rec`), live. Returns where
/// the settings it replaced were saved (None when nothing changed).
#[tauri::command]
fn library_load(state: State<AppState>, path: String, rec: String, allow_guessed: bool) -> Res<Option<String>> {
    read_only()?;
    let f = SettingsFile::from_toml(&fs::read_to_string(&path).map_err(err)?).map_err(err)?;
    let r = record(&rec)?;
    if SettingsFile::kind_of(r) != f.tuxsir.kind {
        return Err(format!("that's a {} file", f.tuxsir.kind));
    }
    with_session(&state, |s| replace_record(s, r, &f.settings, allow_guessed, &format!("load-{}", r.name())))
}

#[tauri::command]
fn open_folder(which: String) -> Res<()> {
    let d = match which.as_str() {
        "backups" => backup_dir(),
        _ => library_dir(),
    };
    fs::create_dir_all(&d).map_err(err)?;
    tauri_plugin_opener::open_path(d, None::<&str>).map_err(err)
}

#[tauri::command]
fn autostart_get(app: AppHandle) -> bool {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
fn autostart_set(app: AppHandle, on: bool) -> Res<()> {
    use tauri_plugin_autostart::ManagerExt;
    if on && cfg!(debug_assertions) {
        return Err("Start on login is turned off in development builds (they need the dev server running). Use the installed app.".into());
    }
    let a = app.autolaunch();
    if on { a.enable() } else { a.disable() }.map_err(err)
}

// ------------------------------------------------------------------ app updates

/// The newer version found by the last check, if any.
#[tauri::command]
fn update_state(state: State<AppState>) -> Option<update::Update> {
    state.update.lock().ok()?.clone()
}

/// Look now ("Check now" in Settings).
#[tauri::command]
async fn update_check(app: AppHandle) -> Res<Option<update::Update>> {
    tauri::async_runtime::spawn_blocking(move || update::check(&app)).await.map_err(err)?
}

#[tauri::command]
fn update_auto_get() -> bool {
    update::auto()
}

#[tauri::command]
fn update_auto_set(on: bool) -> Res<()> {
    update::set_auto(on)
}

#[tauri::command]
fn show_window(app: AppHandle) {
    reveal(&app);
}

fn reveal(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

// ------------------------------------------------------------------ tray

const SHORTCUTS: &str = include_str!("../../../data/shortcuts.json");

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn tray_hints() -> String {
    // Only the combos marked "tray", in their short wording: Plasma cuts long tooltips.
    let v: serde_json::Value = serde_json::from_str(SHORTCUTS).unwrap_or_default();
    let mut lines = Vec::new();
    for g in v["groups"].as_array().into_iter().flatten() {
        for i in g["items"].as_array().into_iter().flatten().filter(|i| i["tray"].as_bool() == Some(true)) {
            let does = i["short"].as_str().or(i["does"].as_str()).unwrap_or("");
            lines.push(format!("<b>{}</b>: {}", esc(i["combo"].as_str().unwrap_or("")), esc(does)));
        }
    }
    lines.join("<br/>")
}

struct Tray {
    app: AppHandle,
    /// The saved choice: "theme", or a colour like "#ffffff".
    colour: String,
    /// The colour actually drawn ("theme" resolved to the system's).
    drawn: String,
}

/// The tray icon artwork (single colour, drawn in whatever colour we choose).
const TRAY_SVG: &str = include_str!("../tray/hicolor/scalable/apps/tuxsir-redux-symbolic.svg");

/// Plasma's text colour for panels and windows, from the colour scheme
/// (~/.config/kdeglobals, [Colors:Window] ForegroundNormal). Breeze's default
/// if it can't be read.
fn system_text_colour() -> String {
    let fallback = "#232629".to_string();
    let Some(path) = dirs::config_dir().map(|d| d.join("kdeglobals")) else { return fallback };
    let Ok(text) = fs::read_to_string(path) else { return fallback };
    let mut in_window = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_window = line == "[Colors:Window]";
        } else if in_window {
            if let Some(v) = line.strip_prefix("ForegroundNormal=") {
                let n: Vec<u8> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                if n.len() >= 3 {
                    return format!("#{:02x}{:02x}{:02x}", n[0], n[1], n[2]);
                }
            }
        }
    }
    fallback
}

fn resolve_colour(choice: &str) -> String {
    if choice == "theme" { system_text_colour() } else { choice.to_string() }
}

/// Draw the icon at a few sizes in one colour, as ARGB pixmaps for the tray.
fn tray_pixmaps(colour: &str) -> Vec<ksni::Icon> {
    use resvg::{tiny_skia, usvg};
    let svg = TRAY_SVG
        .replace(".ColorScheme-Text { color:#232629; }", "")
        .replace("class=\"ColorScheme-Text\" fill=\"currentColor\"", &format!("fill=\"{colour}\""));
    let Ok(tree) = usvg::Tree::from_str(&svg, &usvg::Options::default()) else { return vec![] };
    let (w, h) = (tree.size().width(), tree.size().height());
    [16u32, 22, 24, 32, 48, 64]
        .iter()
        .filter_map(|&px| {
            let mut pm = tiny_skia::Pixmap::new(px, px)?;
            let scale = px as f32 / w.max(h);
            let t = tiny_skia::Transform::from_scale(scale, scale).post_translate((px as f32 - w * scale) / 2.0, (px as f32 - h * scale) / 2.0);
            resvg::render(&tree, t, &mut pm.as_mut());
            let mut data = Vec::with_capacity((px * px * 4) as usize);
            for p in pm.pixels() {
                let c = p.demultiply();
                data.extend_from_slice(&[c.alpha(), c.red(), c.green(), c.blue()]);
            }
            Some(ksni::Icon { width: px as i32, height: px as i32, data })
        })
        .collect()
}

/// Redraw the tray icon if the colour to draw has changed (a new choice, or
/// the system colour scheme changed while following it).
fn refresh_tray_colour(app: &AppHandle) {
    if let Some(h) = app.try_state::<Mutex<ksni::blocking::Handle<Tray>>>() {
        if let Ok(h) = h.lock() {
            let colour = read_tray_colour();
            let drawn = resolve_colour(&colour);
            h.update(move |t| {
                if t.colour != colour || t.drawn != drawn {
                    t.colour = colour;
                    t.drawn = drawn;
                }
            });
        }
    }
}

fn tray_colour_path() -> PathBuf {
    data_dir().join(".tray-colour")
}
fn read_tray_colour() -> String {
    fs::read_to_string(tray_colour_path()).map(|s| s.trim().to_string()).ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "theme".into())
}

#[tauri::command]
fn tray_colour_get() -> String {
    read_tray_colour()
}

/// "theme" or "#rrggbb". Saved, and applied to the tray straight away.
#[tauri::command]
fn tray_colour_set(app: AppHandle, colour: String) -> Res<()> {
    let ok = colour == "theme" || (colour.len() == 7 && colour.starts_with('#') && colour[1..].chars().all(|c| c.is_ascii_hexdigit()));
    if !ok {
        return Err(format!("not a colour: {colour}"));
    }
    fs::create_dir_all(data_dir()).map_err(err)?;
    fs::write(tray_colour_path(), &colour).map_err(err)?;
    refresh_tray_colour(&app);
    Ok(())
}

impl ksni::Tray for Tray {
    fn id(&self) -> String {
        "tuxsir-redux".into()
    }
    fn title(&self) -> String {
        "TuxSir Redux".into()
    }
    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        tray_pixmaps(&self.drawn)
    }
    fn tool_tip(&self) -> ksni::ToolTip {
        let b = self.app.state::<AppState>().battery.lock().map(|b| b.now.clone()).unwrap_or_default();
        let found = device::find().map(|(_, _, m)| pad_name(&self.app).unwrap_or_else(|| m.name.into()));
        let state = match (found, b.level) {
            (None, _) => "No controller (connect it in XInput mode)".to_string(),
            (Some(p), Some(l)) => format!("{p} · battery {l}%{}", if b.charging { " (charging)".into() } else { b.left.map(|t| format!(", {t} left")).unwrap_or_default() }),
            (Some(p), None) => format!("{p} connected"),
        };
        // Active profile, if the window's session knows it (never wait for the lock here).
        let prof = self.app.state::<AppState>().session.try_lock().ok()
            .and_then(|g| g.as_ref().map(|s| s.info.active_profile))
            .filter(|n| (1..=4).contains(n));
        let state = match prof {
            Some(n) => format!("{state} · {}", profile_label(n)),
            None => state,
        };
        ksni::ToolTip { icon_name: String::new(), icon_pixmap: tray_pixmaps(&self.drawn), title: format!("TuxSir Redux: {state}"), description: tray_hints() }
    }
    fn activate(&mut self, _x: i32, _y: i32) {
        reveal(&self.app);
    }
    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::*;
        vec![
            StandardItem { label: "Open TuxSir Redux".into(), activate: Box::new(|t: &mut Self| reveal(&t.app)), ..Default::default() }.into(),
            StandardItem {
                label: "Show shortcut hints".into(),
                activate: Box::new(|t: &mut Self| {
                    reveal(&t.app);
                    use tauri::Emitter;
                    let _ = t.app.emit("show-hints", ());
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem { label: "Quit".into(), activate: Box::new(|t: &mut Self| quit(&t.app)), ..Default::default() }.into(),
        ]
    }
}

// ------------------------------------------------------------------ run

/// Quit, ending WebKit's page process outright first. Left to shut down by
/// itself it sometimes crashes in the graphics library's clean-up (libEGL),
/// after its work is done, and the desktop shows a crash message for it.
fn quit(app: &AppHandle) {
    let a = app.clone();
    let queued = app.run_on_main_thread(move || {
        for w in a.webview_windows().values() {
            let _ = w.with_webview(|v| {
                use webkit2gtk::WebViewExt;
                v.inner().terminate_web_process();
            });
        }
        a.exit(0);
    });
    if queued.is_err() {
        app.exit(0);
    }
}

/// Opening the app while it's already running (often hidden in the tray) brings
/// back its window. Two copies would share one controller and notify twice.
/// Must be the first plugin, so a second copy stops before it does anything.
fn one_copy() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    // Development builds count separately from the installed app.
    let id = if cfg!(debug_assertions) { "io.github.tuxsir-redux.dev" } else { "io.github.tuxsir-redux" };
    tauri_plugin_single_instance::Builder::new()
        .dbus_id(id)
        .callback(|app, args, _| {
            // Started hidden at login: the running copy can stay hidden too.
            if !args.iter().any(|a| a == "--minimized") {
                reveal(app);
            }
        })
        .build()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let started_hidden = std::env::args().any(|a| a == "--minimized");
    tauri::Builder::default()
        .plugin(one_copy())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--minimized"])))
        .manage(AppState::default())
        .setup(move |app| {
            let handle = app.handle().clone();
            // Autostart on by default (Owen's choice): turn it on the very first time.
            // Development builds never touch it: they load the page from the dev
            // server (localhost:1420), so starting one at login shows a blank window.
            #[cfg(not(debug_assertions))]
            {
                use tauri_plugin_autostart::ManagerExt;
                let auto = handle.autolaunch();
                let marker = data_dir().join(".autostart-initialised");
                if !marker.exists() {
                    let _ = auto.enable();
                    let _ = fs::create_dir_all(data_dir());
                    let _ = fs::write(&marker, "");
                } else if auto.is_enabled().unwrap_or(false) {
                    // Rewrite the entry so it points at this copy of the app
                    // (an AppImage that was moved, or an older dev-build entry).
                    let _ = auto.enable();
                }
            }
            use ksni::blocking::TrayMethods;
            let colour = read_tray_colour();
            let tray = Tray { app: handle.clone(), drawn: resolve_colour(&colour), colour };
            match tray.spawn() {
                Ok(h) => {
                    app.manage(Mutex::new(h));
                }
                Err(e) => eprintln!("tray unavailable: {e}"),
            }
            let h = handle.clone();
            std::thread::spawn(move || battery_loop(h));
            let h = handle.clone();
            std::thread::spawn(move || heartbeat_loop(h));
            let h = handle.clone();
            std::thread::spawn(move || changes_loop(h));
            // Development builds don't go looking for updates by themselves.
            if !cfg!(debug_assertions) {
                let h = handle.clone();
                std::thread::spawn(move || update::daily_loop(h));
            }
            if started_hidden {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.hide();
                }
            }
            Ok(())
        })
        .on_window_event(|w, e| {
            // Closing the window keeps the app in the tray (Quit is in the tray menu).
            if let WindowEvent::CloseRequested { api, .. } = e {
                api.prevent_close();
                let _ = w.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            health::health_start, health::health_stop, health::health_skip, health::health_state, health::health_history, health::save_report, diagnostics::diagnostic_report, presets::list_presets, presets::preset_load, presets::preset_draft, presets::preset_text, install::update_can_install, install::update_install, install::update_restart, health::calibrate_start, health::calibrate_state,
            present, connect, disconnect, load, apply, input_state, switch_profile, backup, list_backups, list_library,
            restore, battery_state, diagnostics::padctl_running, needs_access, setup_access, library_save, library_load, open_folder, autostart_get, autostart_set, tray_colour_get, tray_colour_set, notify_profile_get, notify_profile_set, profile_names_get, profile_names_set, wrong_mode, show_window,
            copy_profile, name_controller, update_state, update_check, update_auto_get, update_auto_set
        ])
        .run(tauri::generate_context!())
        .expect("error while running TuxSir Redux");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_battery_says_how_long_when_it_knows() {
        assert_eq!(low_battery_text(Some("about 2 hours"), "Cyclone 2"), "About 2 hours left. Plug Cyclone 2 in to charge it.");
        assert_eq!(low_battery_text(None, "it"), "Plug it in to charge it.");
    }

    #[test]
    fn time_left_only_shows_on_battery() {
        // Already learned: 10% in 75 minutes is 8% an hour.
        let learned = || Some(("test-pad".to_string(), battery::Meter::new(battery::Drain { drop: 10.0, secs: 4500.0 })));
        let shown = |charging, dongle| {
            let mut b = BatteryWatch { now: Battery { level: Some(80), charging, left: None }, meter: learned(), ..Default::default() };
            time_left(&mut b, "test-pad", dongle);
            b.now.left
        };
        assert_eq!(shown(false, true).as_deref(), Some("about 10 hours"));
        assert_eq!(shown(true, true), None); // dongle with a wall charger
        assert_eq!(shown(false, false), None); // full, on the cable
    }
}
