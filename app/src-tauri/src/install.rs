//! "Install update": downloads the package this app was installed from, checks
//! its signature, and installs it. Nothing happens without a click.
//!
//! Releases are signed on GitHub when they're built. The signature covers the
//! package and its file name, which has the version in it, so an older release
//! can't be passed off as a new one.

use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use minisign_verify::{PublicKey, Signature};
use tauri::utils::config::BundleType;
use tauri::{AppHandle, Emitter, Manager};

use crate::{err, AppState, Res};

/// Public half of the release signing key, as `tauri signer generate` writes it.
const KEY: &str = include_str!("../update-key.pub");
const DOWNLOADS: &str = "https://github.com/owens2410/tuxsir-redux/releases/download";
const INSTALLED: &str = "/usr/bin/tuxsir-redux";
/// Far more than a package needs (the AppImage is about 85 MB).
const MAX_SIZE: u64 = 400 * 1024 * 1024;
/// What an install that the person cancelled says; the window stays quiet then.
const CANCELLED: &str = "cancelled";

#[derive(Clone, Debug, PartialEq)]
enum Package {
    Deb,
    Rpm,
    /// The AppImage file that's running.
    AppImage(PathBuf),
}

impl Package {
    /// How this app was installed, or None when it can't update itself
    /// (built from source, the AUR, a processor there are no packages for).
    fn this() -> Option<Package> {
        if std::env::consts::ARCH != "x86_64" {
            return None;
        }
        match tauri::utils::platform::bundle_type()? {
            BundleType::Deb => Some(Package::Deb),
            BundleType::Rpm => Some(Package::Rpm),
            BundleType::AppImage => std::env::var_os("APPIMAGE").map(|p| Package::AppImage(p.into())),
            _ => None,
        }
    }

    fn file_name(&self, version: &str) -> String {
        match self {
            Package::Deb => format!("tuxsir-redux_{version}_amd64.deb"),
            Package::Rpm => format!("tuxsir-redux-{version}-1.x86_64.rpm"),
            Package::AppImage(_) => format!("tuxsir-redux_{version}_amd64.AppImage"),
        }
    }
}

/// Tauri keeps keys and signatures as base64 around minisign's own text.
fn unwrap_base64(s: &str) -> Res<String> {
    use base64::Engine;
    let b = base64::engine::general_purpose::STANDARD.decode(s.trim()).map_err(err)?;
    String::from_utf8(b).map_err(err)
}

/// Is `data` the file called `name`, signed with our key?
fn genuine(key: &str, name: &str, data: &[u8], sig: &str) -> Res<()> {
    let bad = |why: String| format!("The download isn't genuine, so it wasn't installed ({why}).");
    let key = unwrap_base64(key).and_then(|k| PublicKey::decode(&k).map_err(err)).map_err(|e| format!("this app has no usable update key: {e}"))?;
    let sig = unwrap_base64(sig).and_then(|s| Signature::decode(&s).map_err(err)).map_err(|e| bad(format!("unreadable signature: {e}")))?;
    key.verify(data, &sig, false).map_err(|e| bad(e.to_string()))?;
    // Signed along with the data, so this can be trusted now.
    if !sig.trusted_comment().split('\t').any(|p| p.strip_prefix("file:") == Some(name)) {
        return Err(bad("it's signed as a different file".into()));
    }
    Ok(())
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder().timeout_connect(Some(Duration::from_secs(20))).timeout_recv_body(Some(Duration::from_secs(1800))).build().into()
}

fn download(url: &str, max: u64, mut progress: impl FnMut(u8)) -> Res<Vec<u8>> {
    let mut r = agent().get(url).header("User-Agent", "tuxsir-redux").call().map_err(|e| format!("couldn't download the update: {e}"))?;
    let size = r.body().content_length();
    let mut from = r.body_mut().as_reader();
    let (mut data, mut part, mut shown) = (Vec::new(), vec![0u8; 256 * 1024], 0);
    loop {
        let n = from.read(&mut part).map_err(|e| format!("the download stopped: {e}"))?;
        if n == 0 {
            break;
        }
        data.extend_from_slice(&part[..n]);
        if data.len() as u64 > max {
            return Err("the download is far too big, so it was stopped".into());
        }
        if let Some(size) = size.filter(|s| *s > 0) {
            let now = (data.len() as u64 * 100 / size).min(100) as u8;
            if now != shown {
                shown = now;
                progress(now);
            }
        }
    }
    if size.is_some_and(|s| s != data.len() as u64) {
        return Err("the download stopped early. Try again.".into());
    }
    Ok(data)
}

/// Get a package and its signature, and only hand it over when it's genuine.
fn fetch(base: &str, key: &str, version: &str, name: &str, progress: impl FnMut(u8)) -> Res<Vec<u8>> {
    let url = format!("{base}/v{version}/{name}");
    let sig = download(&format!("{url}.sig"), 10_000, |_| ()).map_err(|e| format!("this release can't be installed from here ({e})"))?;
    let data = download(&url, MAX_SIZE, progress)?;
    genuine(key, name, &data, &String::from_utf8_lossy(&sig))?;
    Ok(data)
}

/// Swap the running AppImage for the new one: written next to it first, so
/// there's always a whole file in place.
fn replace_appimage(path: &Path, data: &[u8]) -> Res<()> {
    if !data.starts_with(b"\x7fELF") {
        return Err("that isn't an AppImage".into());
    }
    let dir = path.parent().ok_or("the AppImage has no folder")?;
    let cant = |e: std::io::Error| format!("can't replace the AppImage in its folder ({e}). Download the new one instead.");
    let mode = fs::metadata(path).map_err(cant)?.permissions().mode();
    let mut new = tempfile::NamedTempFile::new_in(dir).map_err(cant)?;
    new.write_all(data).map_err(cant)?;
    new.as_file().set_permissions(fs::Permissions::from_mode(mode | 0o111)).map_err(cant)?;
    new.as_file().sync_all().map_err(cant)?;
    new.persist(path).map_err(|e| cant(e.error))?;
    Ok(())
}

/// The system's own package manager, as it would be used by hand. dnf and
/// zypper are told not to look for an RPM signature: ours was just checked.
fn installer(p: &Package, have: impl Fn(&str) -> bool) -> Res<Vec<&'static str>> {
    let ways: &[&[&'static str]] = match p {
        Package::Deb => &[&["apt-get", "install", "-y"]],
        Package::Rpm => &[&["dnf", "install", "-y", "--nogpgcheck"], &["zypper", "--non-interactive", "--no-gpg-checks", "install"]],
        Package::AppImage(_) => &[],
    };
    ways.iter().find(|w| have(w[0])).map(|w| w.to_vec()).ok_or_else(|| "no package manager this app knows. Download the update instead.".into())
}

fn on_path(program: &str) -> bool {
    ["/usr/bin", "/bin", "/usr/sbin"].iter().any(|d| Path::new(d).join(program).exists())
}

/// Install a checked package as administrator (the desktop asks for the password).
fn install_package(p: &Package, name: &str, data: &[u8]) -> Res<()> {
    let how = installer(p, on_path)?;
    // A new folder only this user can write to, removed again at the end.
    let dir = tempfile::Builder::new().prefix("tuxsir-redux-update-").tempdir().map_err(err)?;
    let file = dir.path().join(name);
    fs::write(&file, data).map_err(err)?;
    let out = Command::new("pkexec").args(&how).arg(&file).output().map_err(|e| format!("couldn't ask for the password: {e}"))?;
    match out.status.code() {
        Some(0) => Ok(()),
        // Closed the password window.
        Some(126) => Err(CANCELLED.into()),
        Some(127) => Err("the password wasn't accepted, or there's no password window on this desktop".into()),
        _ => {
            let text = String::from_utf8_lossy(&out.stderr);
            let last = text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("no reason given");
            Err(format!("{} couldn't install it: {last}", how[0]))
        }
    }
}

/// Can this copy of the app install updates itself?
#[tauri::command]
pub fn update_can_install() -> bool {
    !KEY.trim().is_empty() && Package::this().is_some()
}

static BUSY: AtomicBool = AtomicBool::new(false);

/// Download, check and install the update that was found.
#[tauri::command]
pub async fn update_install(app: AppHandle) -> Res<()> {
    let p = Package::this().ok_or("this copy of the app can't update itself")?;
    let version = app.state::<AppState>().update.lock().map_err(err)?.as_ref().map(|u| u.version.clone()).ok_or("there's no update to install")?;
    if BUSY.swap(true, Ordering::SeqCst) {
        return Err("already installing".into());
    }
    let done = tauri::async_runtime::spawn_blocking(move || {
        let name = p.file_name(&version);
        let data = fetch(DOWNLOADS, KEY, &version, &name, |n| drop(app.emit("update-progress", n)))?;
        let _ = app.emit("update-progress", 100);
        match &p {
            Package::AppImage(path) => replace_appimage(path, &data),
            _ => install_package(&p, &name, &data),
        }
    })
    .await;
    BUSY.store(false, Ordering::SeqCst);
    done.map_err(err)?
}

/// Start the new version and close this one.
#[tauri::command]
pub fn update_restart(app: AppHandle) -> Res<()> {
    let program = match Package::this() {
        Some(Package::AppImage(p)) => p,
        _ => INSTALLED.into(),
    };
    // Or the new version would find this one still running and close again.
    tauri_plugin_single_instance::destroy(&app);
    Command::new(program).spawn().map_err(|e| format!("couldn't start the new version: {e}. Quit from the tray and open it again."))?;
    crate::quit(&app);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Made with a throwaway key: `tauri signer sign` on a file holding "hello\n".
    const TEST_KEY: &str = include_str!("../tests/update/test-key.pub");
    const SIG: &str = include_str!("../tests/update/tuxsir-redux_0.3.6-alpha_amd64.deb.sig");
    const NAME: &str = "tuxsir-redux_0.3.6-alpha_amd64.deb";

    #[test]
    fn only_the_right_signed_file_is_genuine() {
        assert_eq!(genuine(TEST_KEY, NAME, b"hello\n", SIG), Ok(()));
        assert!(genuine(TEST_KEY, NAME, b"hello!", SIG).is_err());
        // An older release offered as a newer one.
        assert!(genuine(TEST_KEY, "tuxsir-redux_0.3.7-alpha_amd64.deb", b"hello\n", SIG).unwrap_err().contains("different file"));
        for junk in ["", "bm9wZQ==", "!!"] {
            assert!(genuine(TEST_KEY, NAME, b"hello\n", junk).is_err());
            assert!(genuine(junk, NAME, b"hello\n", SIG).is_err());
        }
        // Another key.
        let other = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEU3NjIwRjE4NDJCNEU4MUYKUldRZjZMUkNHQTlpNTNtbFllY082SXpUNTFUR1BwdldOdWNoYzcvU3h5Tk1hV1E5OVhiYkRucw==";
        assert!(genuine(other, NAME, b"hello\n", SIG).is_err());
    }

    /// A tiny web server for one release; answers `n` requests.
    fn serve(files: Vec<(String, Vec<u8>)>, cut: usize, n: usize) -> String {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        std::thread::spawn(move || {
            for c in l.incoming().take(n) {
                let mut c = c.unwrap();
                let mut b = [0u8; 4096];
                let got = c.read(&mut b).unwrap();
                let path = String::from_utf8_lossy(&b[..got]).split(' ').nth(1).unwrap().to_string();
                match files.iter().find(|(p, _)| *p == path) {
                    Some((p, d)) => {
                        let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", d.len());
                        let _ = c.write_all(&d[..d.len() - if p.ends_with(".sig") { 0 } else { cut }]);
                    }
                    None => drop(write!(c, "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")),
                }
            }
        });
        base
    }

    #[test]
    fn downloads_and_checks() {
        let at = format!("/v0.3.6-alpha/{NAME}");
        let files = |d: &[u8]| vec![(at.clone(), d.to_vec()), (format!("{at}.sig"), SIG.as_bytes().to_vec())];
        let get = |base: &str| fetch(base, TEST_KEY, "0.3.6-alpha", NAME, |_| ());
        assert_eq!(get(&serve(files(b"hello\n"), 0, 2)).unwrap(), b"hello\n");
        assert!(get(&serve(files(b"HELLO\n"), 0, 2)).unwrap_err().contains("isn't genuine"));
        assert!(get(&serve(files(b"hello\n"), 3, 2)).is_err()); // broke off halfway
        assert!(get(&serve(vec![], 0, 1)).unwrap_err().contains("can't be installed from here")); // unsigned release
        assert!(download(&format!("{}{at}", serve(files(b"hello\n"), 0, 1)), 3, |_| ()).unwrap_err().contains("too big"));
    }

    #[test]
    fn swaps_an_appimage_only_for_an_appimage() {
        let d = tempfile::tempdir().unwrap();
        let f = d.path().join("app.AppImage");
        fs::write(&f, b"old").unwrap();
        fs::set_permissions(&f, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(replace_appimage(&f, b"<html>").is_err());
        assert_eq!(fs::read(&f).unwrap(), b"old");
        replace_appimage(&f, b"\x7fELF new").unwrap();
        assert_eq!(fs::read(&f).unwrap(), b"\x7fELF new");
        assert_eq!(fs::metadata(&f).unwrap().permissions().mode() & 0o777, 0o755);
        assert_eq!(fs::read_dir(d.path()).unwrap().count(), 1);
        assert!(replace_appimage(&d.path().join("gone/app"), b"\x7fELF").is_err());
    }

    /// Before publishing: `TUXSIR_RELEASE=folder cargo test -p tuxsir-redux release_files -- --ignored`
    /// checks downloaded packages and their .sig files against the real key.
    #[test]
    #[ignore]
    fn release_files_are_signed() {
        let dir = PathBuf::from(std::env::var("TUXSIR_RELEASE").expect("set TUXSIR_RELEASE"));
        for p in [Package::Deb, Package::Rpm, Package::AppImage(PathBuf::new())] {
            let name = p.file_name(env!("CARGO_PKG_VERSION"));
            let read = |n: &str| fs::read(dir.join(n)).unwrap_or_else(|e| panic!("{n}: {e}"));
            assert_eq!(genuine(KEY, &name, &read(&name), &String::from_utf8_lossy(&read(&format!("{name}.sig")))), Ok(()), "{name}");
        }
    }

    /// Really installs a release on this PC, the way the button does, password
    /// window included: `TUXSIR_RELEASE=folder cargo test -p tuxsir-redux install_release -- --ignored`
    #[test]
    #[ignore]
    fn install_release_for_real() {
        let dir = PathBuf::from(std::env::var("TUXSIR_RELEASE").expect("set TUXSIR_RELEASE"));
        let p = if on_path("apt-get") { Package::Deb } else { Package::Rpm };
        let name = p.file_name(env!("CARGO_PKG_VERSION"));
        let data = fs::read(dir.join(&name)).unwrap();
        let sig = fs::read_to_string(dir.join(format!("{name}.sig"))).unwrap();
        genuine(KEY, &name, &data, &sig).unwrap();
        install_package(&p, &name, &data).unwrap();
    }

    #[test]
    fn uses_the_systems_package_manager() {
        let only = |n: &'static str| move |p: &str| p == n;
        assert_eq!(installer(&Package::Deb, only("apt-get")).unwrap()[0], "apt-get");
        assert_eq!(installer(&Package::Rpm, only("dnf")).unwrap()[0], "dnf");
        assert_eq!(installer(&Package::Rpm, only("zypper")).unwrap()[0], "zypper");
        assert!(installer(&Package::Deb, only("pacman")).is_err());
        assert_eq!(Package::Rpm.file_name("0.3.4-alpha"), "tuxsir-redux-0.3.4-alpha-1.x86_64.rpm");
    }
}
