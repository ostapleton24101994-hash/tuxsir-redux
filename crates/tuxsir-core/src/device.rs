//! Talking to the pad over Linux hidraw: by cable or through the 2.4 GHz dongle, XInput mode.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write as _};
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::protocol::{self, Record, Write, REPORT_LEN};
use crate::Error;

pub const VID: u16 = 0x3537;
/// Wired, XInput mode. The config channel only exists in XInput mode.
pub const PID_WIRED_XINPUT: u16 = 0x1053;
/// The 2.4 GHz dongle while the pad is connected to it in XInput mode
/// (3537:0575 when idle). Same config channel, messages passed straight through.
pub const PID_DONGLE_XINPUT: u16 = 0x100b;
/// Usage page 0xFFF0 in the report descriptor marks the config interface.
const VENDOR_PAGE: [u8; 3] = [0x06, 0xf0, 0xff];
/// How long to wait for an answer before resending. Answers normally take
/// ~25 ms; over the dongle one occasionally gets lost and GameSir Connect
/// resends after ~200 ms (capture 112). Resending is safe: reads change
/// nothing and a repeated write puts the same bytes in the same place.
const ANSWER_WAIT: Duration = Duration::from_millis(250);
const ATTEMPTS: usize = 5;

/// How the pad is connected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connection {
    WiredXInput,
    DongleXInput,
}

impl std::fmt::Display for Connection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Connection::WiredXInput => write!(f, "wired USB, XInput mode"),
            Connection::DongleXInput => write!(f, "2.4 GHz dongle, XInput mode"),
        }
    }
}

/// Find the hidraw node of the pad's config interface. A cable connection
/// wins over the dongle if both are present.
pub fn find() -> Option<(PathBuf, Connection)> {
    let mut nodes: Vec<_> = fs::read_dir("/sys/class/hidraw").ok()?.flatten().collect();
    nodes.sort_by_key(|e| e.file_name());
    for (pid, conn) in [(PID_WIRED_XINPUT, Connection::WiredXInput), (PID_DONGLE_XINPUT, Connection::DongleXInput)] {
        let want = format!("HID_ID=0003:{:08X}:{:08X}", VID, pid);
        for e in &nodes {
            let dev = e.path().join("device");
            let uevent = fs::read_to_string(dev.join("uevent")).unwrap_or_default();
            let desc = fs::read(dev.join("report_descriptor")).unwrap_or_default();
            if uevent.lines().any(|l| l == want) && desc.windows(3).any(|w| w == VENDOR_PAGE) {
                return Some((PathBuf::from("/dev").join(e.file_name()), conn));
            }
        }
    }
    None
}

/// Something that sends packets: the real pad, or a recorder for dry runs and tests.
pub trait Transport {
    /// Send one 64-byte packet. If `answer` is set, wait for the `10 <answer>` reply.
    fn xfer(&mut self, packet: &[u8; REPORT_LEN], answer: Option<u8>) -> Result<Vec<u8>, Error>;
    /// The newest 0x12 input report already received, if any. Sends nothing.
    fn latest_input(&mut self) -> Result<Option<Vec<u8>>, Error> {
        Ok(None)
    }
}

/// Callback for every packet sent and answer received.
pub type PacketLog = Box<dyn FnMut(&str, &[u8]) + Send>;

pub struct Hidraw {
    file: File,
    pub path: PathBuf,
    pub connection: Connection,
    /// Called with every packet sent and answer received (for `--verbose`).
    pub log: Option<PacketLog>,
}

impl Hidraw {
    pub fn open() -> Result<Hidraw, Error> {
        let (path, connection) = find().ok_or(Error::NotFound)?;
        let file = OpenOptions::new().read(true).write(true).open(&path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::PermissionDenied {
                Error::Permission(path.clone())
            } else {
                Error::Io(e)
            }
        })?;
        Ok(Hidraw { file, path, connection, log: None })
    }

    fn wait_readable(&self, left: Duration) -> Result<bool, Error> {
        let mut pfd = libc::pollfd { fd: self.file.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        let ms = left.as_millis().min(i32::MAX as u128) as i32;
        // SAFETY: one valid pollfd for an fd we own.
        let n = unsafe { libc::poll(&mut pfd, 1, ms) };
        if n < 0 {
            return Err(Error::Io(std::io::Error::last_os_error()));
        }
        Ok(n > 0)
    }
}

impl Hidraw {
    /// Wait up to ANSWER_WAIT for a `10 <want>` answer.
    fn answer(&mut self, want: u8) -> Result<Option<Vec<u8>>, Error> {
        let start = Instant::now();
        let mut buf = [0u8; 128];
        while let Some(left) = ANSWER_WAIT.checked_sub(start.elapsed()) {
            if !self.wait_readable(left)? {
                break;
            }
            let n = self.file.read(&mut buf)?;
            // Skip the 0x12 state stream and anything else that isn't our answer.
            if n >= 2 && buf[0] == protocol::REPORT_ANSWER && buf[1] == want {
                if let Some(log) = &mut self.log {
                    log("pad->PC", &buf[..n]);
                }
                return Ok(Some(buf[..n].to_vec()));
            }
        }
        Ok(None)
    }

    /// Throw away anything already waiting (e.g. a late answer to an earlier resend).
    fn drain(&mut self) -> Result<(), Error> {
        let mut buf = [0u8; 128];
        while self.wait_readable(Duration::ZERO)? {
            let _ = self.file.read(&mut buf)?;
        }
        Ok(())
    }
}

impl Transport for Hidraw {
    fn latest_input(&mut self) -> Result<Option<Vec<u8>>, Error> {
        // The pad streams 0x12 reports at the report rate; keep only the newest.
        let mut buf = [0u8; 128];
        let mut last = None;
        let (mut total, mut other) = (0u32, 0u32); // for TUXSIR_DEBUG_INPUT
        while self.wait_readable(Duration::ZERO)? {
            let n = self.file.read(&mut buf)?;
            total += 1;
            if n > 0 && buf[0] == protocol::INPUT_REPORT {
                last = Some(buf[..n].to_vec());
            } else {
                other += 1;
            }
        }
        if std::env::var_os("TUXSIR_DEBUG_INPUT").is_some() {
            eprintln!("INPUTDBG read {total} reports, {other} not 0x12, got_input={}", last.is_some());
        }
        Ok(last)
    }
    fn xfer(&mut self, packet: &[u8; REPORT_LEN], answer: Option<u8>) -> Result<Vec<u8>, Error> {
        self.drain()?;
        for attempt in 0..ATTEMPTS {
            if let Some(log) = &mut self.log {
                log(if attempt == 0 { "PC->pad" } else { "PC->pad (resend)" }, packet);
            }
            self.file.write_all(packet)?;
            let Some(want) = answer else { return Ok(Vec::new()) };
            if let Some(a) = self.answer(want)? {
                return Ok(a);
            }
        }
        Err(Error::Timeout(protocol::show(packet)))
    }
}

/// High-level commands, on any transport.
pub struct Pad<T: Transport> {
    pub t: T,
}

impl<T: Transport> Pad<T> {
    pub fn new(t: T) -> Self {
        Pad { t }
    }

    /// Live stick and trigger positions from the input stream (read-only).
    pub fn input(&mut self) -> Result<Option<protocol::Input>, Error> {
        Ok(self.t.latest_input()?.and_then(|r| protocol::Input::parse(&r)))
    }

    /// Pad firmware, and the dongle's when connected through it.
    pub fn firmware(&mut self) -> Result<(String, Option<String>), Error> {
        let a = self.t.xfer(&protocol::simple_packet(protocol::CMD_FIRMWARE), Some(protocol::ANS_FIRMWARE))?;
        Ok(protocol::parse_firmware(&a))
    }

    pub fn active_profile(&mut self) -> Result<u8, Error> {
        let a = self.t.xfer(&protocol::simple_packet(protocol::CMD_ACTIVE_PROFILE), Some(protocol::ANS_ACTIVE_PROFILE))?;
        a.get(2).copied().ok_or(Error::BadAnswer)
    }

    pub fn read(&mut self, rec: Record) -> Result<Vec<u8>, Error> {
        let mut out = Vec::with_capacity(rec.len());
        while out.len() < rec.len() {
            let off = out.len();
            let n = (rec.len() - off).min(protocol::CHUNK);
            let a = self.t.xfer(&protocol::read_packet(rec, off, n), Some(protocol::ANS_READ))?;
            // Answer: 10 05 rec hi lo len data...
            if a.len() < 6 + n || a[2] != rec.id() || usize::from(a[3]) << 8 | usize::from(a[4]) != off {
                return Err(Error::BadAnswer);
            }
            out.extend_from_slice(&a[6..6 + n]);
        }
        Ok(out)
    }

    pub fn write(&mut self, w: &Write) -> Result<(), Error> {
        for p in w.packets() {
            let a = self.t.xfer(&p, Some(protocol::ANS_ACK))?;
            if a.get(2) != Some(&0) {
                return Err(Error::Refused(protocol::show(&p)));
            }
        }
        Ok(())
    }

    pub fn set_active(&mut self, rec: Record) -> Result<(), Error> {
        let a = self.t.xfer(&protocol::set_active_packet(rec), Some(protocol::ANS_ACK))?;
        if a.get(2) != Some(&0) {
            return Err(Error::Refused(protocol::show(&protocol::set_active_packet(rec))));
        }
        Ok(())
    }
}
