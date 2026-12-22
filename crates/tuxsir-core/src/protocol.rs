//! Packet building and record layout constants. See PROTOCOL.md.

/// Report ID + 63 bytes.
pub const REPORT_LEN: usize = 64;
/// Largest data block per read or write message (what GameSir Connect uses).
pub const CHUNK: usize = 0x3A;

pub const PROFILE_LEN: usize = 680;
pub const LIGHTS_LEN: usize = 635;

pub const REPORT_OUT: u8 = 0x0F;
pub const REPORT_ANSWER: u8 = 0x10;

pub const CMD_WRITE: u8 = 0x03;
pub const CMD_READ: u8 = 0x04;
pub const CMD_SET_ACTIVE: u8 = 0x07;
pub const CMD_FIRMWARE: u8 = 0x09;
pub const CMD_ACTIVE_PROFILE: u8 = 0x0B;

pub const ANS_READ: u8 = 0x05;
pub const ANS_ACK: u8 = 0x06;
pub const ANS_FIRMWARE: u8 = 0x0A;
pub const ANS_ACTIVE_PROFILE: u8 = 0x0C;
/// Sent by the pad, unasked, when a button combo on the pad changed something:
/// `10 0F rec hi lo 00 len` (captures 126-134).
pub const ANS_CHANGED: u8 = 0x0F;
/// The "record" a profile switch on the pad points at (`10 0F 30 ...`).
pub const REC_ACTIVE_PROFILE: u8 = 0x30;

/// "This part of my memory changed", from a combo pressed on the pad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Changed {
    /// 1-4 profiles, 5 shift layer, 0x20 lights, 0x30 active profile.
    pub rec: u8,
    pub offset: u16,
    pub len: u16,
}

impl Changed {
    pub fn parse(a: &[u8]) -> Option<Changed> {
        if a.len() < 7 || a[0] != REPORT_ANSWER || a[1] != ANS_CHANGED {
            return None;
        }
        Some(Changed { rec: a[2], offset: u16::from(a[3]) << 8 | u16::from(a[4]), len: u16::from(a[5]) << 8 | u16::from(a[6]) })
    }
    /// The record it is about, unless it's the active-profile slot.
    pub fn record(self) -> Option<Record> {
        match self.rec {
            1..=4 => Some(Record::Profile(self.rec)),
            5 => Some(Record::Shift),
            0x20 => Some(Record::Lights),
            _ => None,
        }
    }
}

/// A config record on the pad.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Record {
    /// Profiles 1-4.
    Profile(u8),
    /// Record 5: the shift layer (same layout as a profile).
    Shift,
    /// Record 0x20: lights.
    Lights,
}

impl Record {
    pub fn id(self) -> u8 {
        match self {
            Record::Profile(n) => n,
            Record::Shift => 5,
            Record::Lights => 0x20,
        }
    }

    #[allow(clippy::len_without_is_empty)]
    pub fn len(self) -> usize {
        match self {
            Record::Lights => LIGHTS_LEN,
            _ => PROFILE_LEN,
        }
    }

    /// Every record, in the order a full backup stores them.
    pub fn all() -> [Record; 6] {
        [
            Record::Profile(1),
            Record::Profile(2),
            Record::Profile(3),
            Record::Profile(4),
            Record::Shift,
            Record::Lights,
        ]
    }

    /// Name used in backup files and on the command line.
    pub fn name(self) -> String {
        match self {
            Record::Profile(n) => format!("profile{n}"),
            Record::Shift => "shift".into(),
            Record::Lights => "lights".into(),
        }
    }

    pub fn parse(s: &str) -> Option<Record> {
        let s = s.trim().to_ascii_lowercase();
        let s = s.strip_prefix("profile").unwrap_or(&s);
        match s {
            "1" | "2" | "3" | "4" => Some(Record::Profile(s.parse().ok()?)),
            "5" | "shift" => Some(Record::Shift),
            "lights" => Some(Record::Lights),
            _ => None,
        }
    }
}

fn pad(mut p: Vec<u8>) -> [u8; REPORT_LEN] {
    assert!(p.len() <= REPORT_LEN, "packet too long");
    p.resize(REPORT_LEN, 0);
    p.try_into().unwrap()
}

/// "Still here": the pad only streams its 0x12 input reports while it gets one
/// of these at least every 2 s. GameSir Connect sends one a second. Changes
/// nothing on the pad, and isn't answered.
pub fn heartbeat_packet() -> [u8; REPORT_LEN] {
    pad(vec![REPORT_OUT, CMD_HEARTBEAT])
}

pub fn read_packet(rec: Record, offset: usize, len: usize) -> [u8; REPORT_LEN] {
    assert!(len <= CHUNK && offset <= 0xFFFF);
    pad(vec![REPORT_OUT, CMD_READ, rec.id(), (offset >> 8) as u8, offset as u8, len as u8])
}

pub fn write_packet(rec: Record, offset: usize, data: &[u8]) -> [u8; REPORT_LEN] {
    assert!(data.len() <= CHUNK && offset <= 0xFFFF);
    let mut p = vec![REPORT_OUT, CMD_WRITE, rec.id(), (offset >> 8) as u8, offset as u8, data.len() as u8];
    p.extend_from_slice(data);
    pad(p)
}

pub fn set_active_packet(rec: Record) -> [u8; REPORT_LEN] {
    pad(vec![REPORT_OUT, CMD_SET_ACTIVE, rec.id()])
}

pub fn simple_packet(cmd: u8) -> [u8; REPORT_LEN] {
    pad(vec![REPORT_OUT, cmd, 0])
}

/// Firmware answer: ASCII digits separated by NULs. The first four are the
/// pad (`'0' 00 '3' 00 '2' 00 '6'` -> "3.2.6"); through the 2.4 GHz dongle
/// four more follow with the dongle's own version (capture 112: "0116" -> "1.1.6").
pub fn parse_firmware(ans: &[u8]) -> (String, Option<String>) {
    let digits: Vec<u8> = ans.iter().skip(2).step_by(2).take_while(|b| b.is_ascii_digit()).copied().collect();
    let fmt = |d: &[u8]| {
        let s = String::from_utf8_lossy(d).into_owned();
        let s = s.trim_start_matches('0');
        s.chars().map(String::from).collect::<Vec<_>>().join(".")
    };
    let pad = fmt(&digits[..digits.len().min(4)]);
    let dongle = (digits.len() >= 8).then(|| fmt(&digits[4..8]));
    (pad, dongle)
}

/// A planned write: `data` goes to `offset` in `record`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Write {
    pub record: Record,
    pub offset: usize,
    pub data: Vec<u8>,
}

impl Write {
    pub fn packets(&self) -> Vec<[u8; REPORT_LEN]> {
        self.data
            .chunks(CHUNK)
            .enumerate()
            .map(|(i, c)| write_packet(self.record, self.offset + i * CHUNK, c))
            .collect()
    }
}

/// The byte ranges where `new` differs from `old`, merged when fewer than 4
/// equal bytes separate them (saves packets).
pub fn diff(record: Record, old: &[u8], new: &[u8]) -> Vec<Write> {
    assert_eq!(old.len(), new.len());
    let mut out = Vec::new();
    let mut i = 0;
    while i < new.len() {
        if old[i] == new[i] {
            i += 1;
            continue;
        }
        let start = i;
        let mut end = i + 1;
        let mut same = 0;
        let mut j = end;
        while j < new.len() && same < 4 {
            if old[j] == new[j] {
                same += 1;
            } else {
                same = 0;
                end = j + 1;
            }
            j += 1;
        }
        out.push(Write { record, offset: start, data: new[start..end].to_vec() });
        i = end;
    }
    out
}

/// Short hex form of a packet, trailing zeros trimmed (at least 6 bytes).
/// Writes always show their full data, even when it ends in zeros.
pub fn show(p: &[u8]) -> String {
    let mut used = p.iter().rposition(|b| *b != 0).map_or(1, |i| i + 1).max(6);
    if p.len() >= 6 && p[0] == REPORT_OUT && p[1] == CMD_WRITE {
        used = used.max((6 + p[5] as usize).min(p.len()));
    }
    p[..used].iter().map(|b| format!("{b:02x}")).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packets_match_captures() {
        // capture 096: lights brightness write
        let w = write_packet(Record::Lights, 4, &[0x33]);
        assert_eq!(&w[..7], &[0x0f, 0x03, 0x20, 0x00, 0x04, 0x01, 0x33]);
        assert_eq!(w.len(), 64);
        // capture 000: first read of record 1
        assert_eq!(&read_packet(Record::Profile(1), 0x3a, 0x3a)[..6], &[0x0f, 0x04, 0x01, 0x00, 0x3a, 0x3a]);
        assert_eq!(&set_active_packet(Record::Profile(3))[..3], &[0x0f, 0x07, 0x03]);
    }

    #[test]
    fn show_keeps_written_zeros() {
        assert_eq!(show(&write_packet(Record::Lights, 4, &[0])), "0f 03 20 00 04 01 00");
        assert_eq!(show(&read_packet(Record::Lights, 0, 0x3a)), "0f 04 20 00 00 3a");
    }

    #[test]
    fn firmware_parses() {
        let wired = [0x10, 0x0a, b'0', 0, b'3', 0, b'2', 0, b'6', 0, 0, 0];
        assert_eq!(parse_firmware(&wired), ("3.2.6".into(), None));
        let dongle = [0x10, 0x0a, b'0', 0, b'3', 0, b'2', 0, b'6', 0, b'0', 0, b'1', 0, b'1', 0, b'6', 0, 0, 0];
        assert_eq!(parse_firmware(&dongle), ("3.2.6".into(), Some("1.1.6".into())));
    }

    #[test]
    fn parses_change_notes() {
        // Captures 126 (profile switch), 128 (hair trigger), 131 (light slot).
        let p = [0x10, 0x0F, 0x30, 0, 0, 0, 1];
        assert_eq!(Changed::parse(&p), Some(Changed { rec: 0x30, offset: 0, len: 1 }));
        assert_eq!(Changed::parse(&p).unwrap().record(), None);
        let h = Changed::parse(&[0x10, 0x0F, 0x01, 0x01, 0xFA, 0x00, 0x03]).unwrap();
        assert_eq!((h.offset, h.len, h.record()), (506, 3, Some(Record::Profile(1))));
        assert_eq!(Changed::parse(&[0x10, 0x0F, 0x20, 0, 0, 0, 1]).unwrap().record(), Some(Record::Lights));
        assert_eq!(Changed::parse(&[0x10, 0x06, 0x00, 0, 0, 0, 0]), None);
    }

    #[test]
    fn diff_merges_close_ranges_and_splits_far_ones() {
        let old = vec![0u8; 100];
        let mut new = old.clone();
        new[10] = 1;
        new[12] = 1; // 1 equal byte between: merged
        new[50] = 1; // far away: separate
        let w = diff(Record::Profile(2), &old, &new);
        assert_eq!(w.len(), 2);
        assert_eq!((w[0].offset, w[0].data.len()), (10, 3));
        assert_eq!((w[1].offset, w[1].data.len()), (50, 1));
        assert!(diff(Record::Profile(2), &old, &old).is_empty());
    }

    #[test]
    fn long_writes_are_chunked() {
        let w = Write { record: Record::Lights, offset: 1, data: vec![7; 79] };
        let p = w.packets();
        assert_eq!(p.len(), 2);
        assert_eq!(&p[0][..6], &[0x0f, 0x03, 0x20, 0x00, 0x01, 0x3a]); // as in capture 099
        assert_eq!(&p[1][..6], &[0x0f, 0x03, 0x20, 0x00, 0x3b, 0x15]);
    }
}

/// Report ID of the input stream the pad sends at the report rate.
pub const INPUT_REPORT: u8 = 0x12;
const CMD_HEARTBEAT: u8 = 0xF2;

/// Live input from a 0x12 report (PROTOCOL.md, "Input stream"). Sticks are
/// 0-255 with 128 = centre and Y 0 = up; triggers 0-255. `raw_*` is the
/// position before the pad applies deadzones and curves.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Input {
    pub left: [u8; 2],
    pub right: [u8; 2],
    pub lt: u8,
    pub rt: u8,
    pub raw_left: [u8; 2],
    pub raw_right: [u8; 2],
    pub raw_lt: u8,
    pub raw_rt: u8,
    /// Buttons physically held (key names as in keys.rs, e.g. "a", "lb", "l4").
    pub pressed: Vec<&'static str>,
    /// Buttons the pad is sending to the PC after remapping.
    pub sent: Vec<&'static str>,
    /// Turning speed on three axes, raw (0 = still).
    pub gyro: [i16; 3],
    /// Pull on three axes, raw: 8192 = 1 g, on the middle one when lying flat.
    pub accel: [i16; 3],
    /// Battery level 0-100 (byte 36). Confirmed against GameSir Connect on the dongle.
    pub battery: u8,
    /// A cable is supplying power (byte 35): wired, or a charger while on the dongle.
    pub charging: bool,
}

/// Bytes 5-7 (sent) and 58-60 (physical): hat + face, shoulders/sticks, extras.
fn buttons(b: &[u8]) -> Vec<&'static str> {
    let mut v = Vec::new();
    // D-pad hat in the low nibble: 0 up, clockwise in eighths; 0x0F = centred.
    const HAT: [&[&str]; 8] = [&["up"], &["up", "right"], &["right"], &["down", "right"], &["down"], &["down", "left"], &["left"], &["up", "left"]];
    if let Some(h) = HAT.get((b[0] & 0x0F) as usize) {
        v.extend_from_slice(h);
    }
    let bits: [(usize, u8, &str); 17] = [
        (0, 0x10, "x"), (0, 0x20, "a"), (0, 0x40, "b"), (0, 0x80, "y"),
        (1, 0x01, "lb"), (1, 0x02, "rb"), (1, 0x04, "lt"), (1, 0x08, "rt"),
        (1, 0x10, "view"), (1, 0x20, "menu"), (1, 0x40, "l3"), (1, 0x80, "r3"),
        (2, 0x01, "home"), (2, 0x02, "share"), (2, 0x08, "l4"), (2, 0x10, "r4"), (2, 0x20, "m"),
    ];
    for (i, m, n) in bits {
        if b[i] & m != 0 {
            v.push(n);
        }
    }
    v
}

/// The dongle sends all-zero input reports while it has no pad to pass on
/// (captures 117, 138, 140). They aren't real input: taken literally they'd
/// mean a 0% battery and both sticks held up-left.
pub fn is_blank_input(r: &[u8]) -> bool {
    r.len() >= 63 && r[0] == INPUT_REPORT && r[1..63].iter().all(|b| *b == 0)
}

impl Input {
    pub fn parse(r: &[u8]) -> Option<Input> {
        if r.len() < 63 || r[0] != INPUT_REPORT || is_blank_input(r) {
            return None;
        }
        let i16_at = |at: usize| i16::from_le_bytes([r[at], r[at + 1]]);
        Some(Input {
            left: [r[1], r[2]],
            right: [r[3], r[4]],
            lt: r[8],
            rt: r[9],
            raw_left: [r[54], r[55]],
            raw_right: [r[56], r[57]],
            raw_lt: r[61],
            raw_rt: r[62],
            pressed: buttons(&r[58..61]),
            sent: buttons(&r[5..8]),
            gyro: [i16_at(13), i16_at(15), i16_at(17)],
            accel: [i16_at(19), i16_at(21), i16_at(23)],
            battery: r[36].min(100),
            charging: r[35] != 0,
        })
    }
}

#[cfg(test)]
mod input_tests {
    use super::*;
    #[test]
    fn parses_left_stick_up() {
        // Read from the dongle on 2026-12-19 with the left stick held up.
        let mut r = vec![0u8; 64];
        r[..5].copy_from_slice(&[0x12, 0xa4, 0x05, 0x80, 0x80]);
        r[54..58].copy_from_slice(&[0xa3, 0x04, 0x81, 0x7f]);
        r[61] = 0x1a;
        let i = Input::parse(&r).unwrap();
        assert_eq!(i.left, [0xa4, 0x05]);
        assert_eq!(i.raw_left, [0xa3, 0x04]);
        assert_eq!(i.raw_lt, 0x1a);
        assert!(Input::parse(&r[..40]).is_none());
        // L4 held while remapped to LB (2026-12-19): physical L4, sent LB.
        r[5] = 0x0f; r[6] = 0x01; r[7] = 0; r[58] = 0x0f; r[59] = 0; r[60] = 0x08;
        let i = Input::parse(&r).unwrap();
        assert_eq!(i.pressed, vec!["l4"]);
        assert_eq!(i.sent, vec!["lb"]);
        r[58] = 0x22; // A + D-pad right
        assert_eq!(Input::parse(&r).unwrap().pressed, vec!["right", "a", "l4"]);
    }

    #[test]
    fn ignores_blank_dongle_reports() {
        // Capture 117, just after the pad dropped off the dongle: all zero
        // except the last byte.
        let mut r = vec![0u8; 64];
        r[0] = 0x12;
        r[63] = 0xee;
        assert!(is_blank_input(&r));
        assert!(Input::parse(&r).is_none());
        // A real report with a truly empty battery still counts.
        r[1..5].copy_from_slice(&[0x80; 4]);
        assert_eq!(Input::parse(&r).unwrap().battery, 0);
    }

    #[test]
    fn heartbeat_matches_the_capture() {
        // Capture 001: 0F F2, then zeros to 64 bytes.
        let p = heartbeat_packet();
        assert_eq!((p.len(), &p[..2]), (64, &[0x0f, 0xf2][..]));
        assert!(p[2..].iter().all(|&b| b == 0));
    }

    #[test]
    fn parses_battery_and_charging() {
        // 2026-12-19: dongle on battery, GameSir Connect showed 88%.
        let mut r = vec![0u8; 64];
        r[0] = 0x12;
        r[36] = 0x58;
        let i = Input::parse(&r).unwrap();
        assert_eq!((i.battery, i.charging), (88, false));
        // Dongle + wall charger: charging symbol, 100%.
        r[35] = 1;
        r[36] = 0x64;
        let i = Input::parse(&r).unwrap();
        assert_eq!((i.battery, i.charging), (100, true));
    }
}
