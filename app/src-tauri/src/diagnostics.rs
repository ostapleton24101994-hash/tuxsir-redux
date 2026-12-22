//! A report to paste into a bug report: versions, how the controller is seen
//! by the system, and what else might be using it. Works without a connection,
//! because that's often the problem. Never includes the serial number, the
//! controller's own name or code, the computer's name, or anything with a
//! user name in it. Only reads.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager};
use tuxsir_core::device::{self, Listener};

use crate::{err, health, AppState, Res};

const RULE: &str = "70-tuxsir-redux.rules";
/// Programs that read or take over controllers, by process name.
const OTHERS: [(&str, &str); 9] = [
    ("padctl", "padctl"), ("steam", "Steam"), ("inputplumber", "InputPlumber"), ("input-remapper", "Input Remapper"),
    ("sc-controller", "SC Controller"), ("antimicrox", "AntiMicroX"), ("xboxdrv", "xboxdrv"), ("hhd", "Handheld Daemon"), ("qemu-system", "a virtual machine (QEMU)"),
];

fn text(p: impl AsRef<Path>) -> String {
    fs::read_to_string(p).unwrap_or_default().trim().to_string()
}
fn env(k: &str) -> String {
    std::env::var(k).unwrap_or_default()
}
fn or<'a>(s: &'a str, none: &'a str) -> &'a str {
    if s.is_empty() { none } else { s }
}

/// PRETTY_NAME="Ubuntu 26.04 LTS" from os-release.
fn os_name(os_release: &str) -> String {
    os_release.lines().find_map(|l| l.strip_prefix("PRETTY_NAME=")).unwrap_or("unknown").trim_matches('"').to_string()
}

/// How the app got here, without giving away folders.
fn installed_as(exe: &Path, appimage: bool) -> &'static str {
    if appimage {
        "AppImage"
    } else if cfg!(debug_assertions) {
        "development build"
    } else if exe.starts_with("/usr") {
        "package (.deb, .rpm or AUR)"
    } else {
        "somewhere else"
    }
}

fn processes() -> impl Iterator<Item = String> {
    fs::read_dir("/proc").into_iter().flatten().flatten().map(|e| text(e.path().join("comm"))).filter(|c| !c.is_empty())
}

/// padctl (0.1.33) passes on the buttons as physically pressed, so games miss
/// the pad's own remaps. The button pages warn about it.
#[tauri::command]
pub fn padctl_running() -> bool {
    others(processes()).contains(&"padctl")
}

fn others(names: impl Iterator<Item = String>) -> Vec<&'static str> {
    let names: Vec<String> = names.collect();
    OTHERS.iter().filter(|(p, _)| names.iter().any(|n| n.starts_with(p))).map(|(_, n)| *n).collect()
}

/// GameSir devices, and the Sony and Nintendo ones the pad pretends to be in
/// its other modes, with the driver on each part.
fn usb_devices(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut dirs: Vec<_> = fs::read_dir(root).into_iter().flatten().flatten().map(|e| e.path()).collect();
    dirs.sort();
    for d in dirs {
        let (vid, pid) = (text(d.join("idVendor")), text(d.join("idProduct")));
        if vid != "3537" && !matches!((vid.as_str(), pid.as_str()), ("054c", "09cc") | ("057e", "2009")) {
            continue;
        }
        let mut parts: Vec<_> = fs::read_dir(&d).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.join("bInterfaceNumber").exists()).collect();
        parts.sort();
        let parts: Vec<String> = parts
            .iter()
            .map(|p| {
                let drv = fs::read_link(p.join("driver")).ok().and_then(|l| l.file_name().map(|n| n.to_string_lossy().into_owned()));
                format!("{} {}", u8::from_str_radix(&text(p.join("bInterfaceNumber")), 16).unwrap_or_default(), drv.as_deref().unwrap_or("no driver"))
            })
            .collect();
        out.push(format!("{vid}:{pid} version {} \"{}\", interfaces: {}", text(d.join("bcdDevice")), text(d.join("product")), or(&parts.join(", "), "none")));
    }
    out
}

fn live_input() -> String {
    let mut l = match Listener::open() {
        Ok(l) => l,
        Err(tuxsir_core::Error::NotFound) => return "no controller found".into(),
        Err(e) => return format!("can't listen: {e}"),
    };
    let (start, mut n) = (Instant::now(), 0);
    while start.elapsed() < Duration::from_secs(1) {
        match l.next(Duration::from_millis(200)) {
            Ok(Some(_)) => n += 1,
            Ok(None) => {}
            Err(e) => return format!("stopped: {e}"),
        }
    }
    if n == 0 { "nothing coming in".into() } else { format!("{n} updates in 1 second") }
}

fn build(app: &AppHandle) -> String {
    let mut o = String::from("TuxSir Redux diagnostic report\n");
    let mut section = |title: &str, lines: Vec<(&str, String)>| {
        o.push_str(&format!("\n{title}\n"));
        for (k, v) in lines {
            o.push_str(&format!("  {:<19}{v}\n", format!("{k}:")));
        }
    };

    let exe = std::env::current_exe().unwrap_or_default();
    section("App", vec![
        ("Version", app.package_info().version.to_string()),
        ("Installed as", installed_as(&exe, std::env::var_os("APPIMAGE").is_some()).into()),
        ("WebKitGTK", tauri::webview_version().unwrap_or_else(|_| "unknown".into())),
    ]);
    section("System", vec![
        ("Linux", os_name(&text("/etc/os-release"))),
        ("Kernel", format!("{} ({})", text("/proc/sys/kernel/osrelease"), std::env::consts::ARCH)),
        ("Desktop", format!("{}, {}", or(&env("XDG_CURRENT_DESKTOP"), "unknown"), or(&env("XDG_SESSION_TYPE"), "unknown"))),
    ]);

    let state = app.state::<AppState>();
    let info = state.session.lock().ok().and_then(|g| g.as_ref().map(|s| s.info.clone()));
    let battery = state.battery.lock().map(|b| b.now.clone()).unwrap_or_default();
    let mut pad = match &info {
        Some(i) => vec![
            ("Connected", format!("yes, {} ({})", i.pad.model, i.connection)),
            ("Firmware", format!("{}{}", i.firmware, if i.tested { " (tested)" } else { " (not tested)" })),
            ("Dongle firmware", i.dongle_firmware.clone().unwrap_or_else(|| "not used".into())),
            ("Active profile", i.active_profile.to_string()),
            ("Battery", battery.level.map_or("unknown".into(), |l| format!("{l}%{}", if battery.charging { ", charging" } else { "" }))),
        ],
        None => vec![("Connected", "no".to_string())],
    };
    if let Some(w) = crate::wrong_mode() {
        pad.push(("Mode", format!("{} mode, by {} ({})", w.mode, w.via, if w.sure { "sure" } else { "not sure" })));
    }
    pad.push(("Live input", if info.is_some() { live_input() } else { "not checked (not connected)".into() }));
    if let Some(l) = info.as_ref().and_then(|i| health::last_summary(&i.pad.id)) {
        pad.push(("Last health check", l));
    }
    section("Controller", pad);

    let usb = usb_devices(Path::new("/sys/bus/usb/devices"));
    let node = device::find().map(|(p, ..)| p);
    let access = match &node {
        None => "no settings device found".to_string(),
        Some(p) => match fs::OpenOptions::new().read(true).write(true).open(p) {
            Ok(_) => format!("{} can be opened", p.display()),
            Err(e) => format!("{} can't be opened: {e}", p.display()),
        },
    };
    // /lib is usually the same folder as /usr/lib, so go by the real path.
    let mut rules: Vec<String> = ["/etc/udev/rules.d", "/usr/lib/udev/rules.d", "/lib/udev/rules.d"]
        .into_iter()
        .filter_map(|d| Some(Path::new(d).join(RULE).canonicalize().ok()?.parent()?.display().to_string()))
        .collect();
    rules.dedup();
    let mut sys: Vec<(&str, String)> = usb.into_iter().map(|u| ("USB", u)).collect();
    if sys.is_empty() {
        sys.push(("USB", "no GameSir controller or dongle found".into()));
    }
    sys.push(("Settings device", access));
    sys.push(("Access rule", if rules.is_empty() { "not installed".into() } else { format!("installed in {}", rules.join(" and ")) }));
    let running = others(processes());
    sys.push(("Also running", or(&running.join(", "), "nothing known that uses controllers").into()));
    section("How Linux sees it", sys);

    o.push_str("\nLeft out on purpose: serial number, controller name, user name and computer name.\n");
    o
}

#[tauri::command]
pub async fn diagnostic_report(app: AppHandle) -> Res<String> {
    tauri::async_runtime::spawn_blocking(move || build(&app)).await.map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_parts() {
        assert_eq!(os_name("NAME=\"X\"\nPRETTY_NAME=\"Ubuntu 26.04 LTS\"\n"), "Ubuntu 26.04 LTS");
        assert_eq!(os_name(""), "unknown");
        assert_eq!(installed_as(Path::new("/home/someone/x"), true), "AppImage");
        let names = ["bash", "steamwebhelper", "steam", "qemu-system-x86"].map(String::from).into_iter();
        assert_eq!(others(names), vec!["Steam", "a virtual machine (QEMU)"]);
    }

    #[test]
    fn usb_list_leaves_out_the_serial_number_and_other_devices() {
        let root = std::env::temp_dir().join(format!("tuxsir-usb-{}", std::process::id()));
        let make = |dev: &str, files: &[(&str, &str)]| {
            fs::create_dir_all(root.join(dev)).unwrap();
            for (f, v) in files {
                fs::write(root.join(dev).join(f), v).unwrap();
            }
        };
        make("3-1", &[("idVendor", "3537\n"), ("idProduct", "1053\n"), ("bcdDevice", "0356\n"), ("product", "Xbox 360 Controller\n"), ("serial", "SECRET123\n")]);
        make("3-1/3-1:1.0", &[("bInterfaceNumber", "00\n")]);
        make("3-1/3-1:1.1", &[("bInterfaceNumber", "01\n")]);
        make("3-2", &[("idVendor", "046d\n"), ("idProduct", "c52b\n"), ("product", "Someone's mouse\n")]);
        let got = usb_devices(&root);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(got, vec!["3537:1053 version 0356 \"Xbox 360 Controller\", interfaces: 0 no driver, 1 no driver"]);
    }
}
