//! A profile record (profiles 1-4 and the shift layer, 680 bytes) as named
//! settings. Byte offsets come from PROTOCOL.md.
//!
//! `decode` reads the settings out of the raw bytes. `encode` puts them back
//! into a copy of the original bytes, so anything not modelled here (unknown
//! bytes, stale data) is left exactly as it was.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::keys;
use crate::protocol::PROFILE_LEN;
use crate::Error;

// ---------------------------------------------------------------- helpers

pub(crate) fn enum_name(v: u8, table: &[(u8, &str)]) -> String {
    table
        .iter()
        .find(|(c, _)| *c == v)
        .map(|(_, n)| n.to_string())
        .unwrap_or_else(|| format!("0x{v:02x}"))
}

pub(crate) fn enum_code(field: &str, s: &str, table: &[(u8, &str)]) -> Result<u8, Error> {
    let l = s.trim().to_ascii_lowercase();
    if let Some(hex) = l.strip_prefix("0x") {
        if let Ok(v) = u8::from_str_radix(hex, 16) {
            return Ok(v);
        }
    }
    table.iter().find(|(_, n)| *n == l).map(|(c, _)| *c).ok_or_else(|| Error::Invalid {
        field: field.into(),
        value: s.into(),
        expected: table.iter().map(|(_, n)| *n).collect::<Vec<_>>().join(", "),
    })
}

fn key_code(field: &str, s: &str) -> Result<u8, Error> {
    keys::code(s).ok_or_else(|| Error::Invalid {
        field: field.into(),
        value: s.into(),
        expected: "a key name (see `tuxsir keys`) or 0xNN".into(),
    })
}

fn pct(field: &str, v: u8) -> Result<u8, Error> {
    if v > 100 {
        return Err(Error::Invalid { field: field.into(), value: v.to_string(), expected: "0-100".into() });
    }
    Ok(v)
}

const TRAJECTORY: &[(u8, &str)] = &[(0, "circle"), (1, "raw")];
const CURVE_PRESET: &[(u8, &str)] = &[(0, "linear"), (1, "accelerate"), (2, "s_curve"), (3, "custom")];
const OUTPUT: &[(u8, &str)] = &[(1, "left_stick"), (2, "right_stick"), (3, "direction_keys"), (4, "mouse")];
const REPORT_RATE: &[(u8, &str)] = &[(0, "250"), (1, "500"), (2, "1000")];
const HAIR_MODE: &[(u8, &str)] = &[(0x00, "off"), (0x81, "adaptive"), (0x82, "fixed")];
const ACTIVATE: &[(u8, &str)] = &[(0, "off"), (1, "hold"), (2, "toggle"), (3, "always")];
const X_AXIS: &[(u8, &str)] = &[(1, "roll"), (2, "yaw"), (3, "yaw_roll")];

// ---------------------------------------------------------------- types

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Range {
    /// Lower end, % (0-100).
    pub initial: u8,
    /// Upper end, % (0-100).
    pub max: u8,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Curve {
    /// linear / accelerate / s_curve / custom (only the app uses this; the pad uses `points`).
    pub preset: String,
    /// 0-100; 50 = straight line.
    pub strength: u8,
    /// Five (x, y) points on 0-255. The pad joins them up.
    pub points: [[u8; 2]; 5],
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DirectionKeys {
    pub up: String,
    pub down: String,
    pub left: String,
    pub right: String,
    pub centre: String,
}

/// The block shared by sticks and motion (stick offsets 552-581).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Shaping {
    pub deadzone: Range,
    pub anti_deadzone: Range,
    pub curve: Curve,
    pub invert_x: bool,
    pub invert_y: bool,
    /// 0-100, 50 = even; lower favours horizontal.
    pub xy_scale: u8,
    /// Used when output = mouse.
    pub mouse_dpi: u8,
    /// left_stick / right_stick / direction_keys / mouse
    pub output: String,
    /// Used when output = direction_keys.
    pub direction_keys: DirectionKeys,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Stick {
    /// circle / raw
    pub trajectory: String,
    #[serde(flatten)]
    pub shaping: Shaping,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HairTrigger {
    /// off / adaptive / fixed
    pub mode: String,
    pub initial: u8,
    pub max: u8,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Trigger {
    pub deadzone: Range,
    pub anti_deadzone: Range,
    pub hair_trigger: HairTrigger,
    pub curve: Curve,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Button {
    pub turbo: bool,
    /// Turbo speed in Hz (0-30).
    pub turbo_hz: u8,
    /// Up to 3 targets. Empty = the button does its normal job.
    pub map: Vec<String>,
    /// "Continuous trigger".
    pub continuous: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MacroAction {
    pub key: String,
    pub hold_ms: u16,
    pub gap_ms: u16,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Macro {
    pub enabled: bool,
    /// false = runs on a single press, true = on a long press.
    pub long_press: bool,
    pub repeat: bool,
    pub actions: Vec<MacroAction>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Motion {
    /// off / hold / toggle / always
    pub activate: String,
    /// Button that activates it, or "none".
    pub activate_button: String,
    /// roll / yaw / yaw_roll
    pub x_axis: String,
    #[serde(flatten)]
    pub shaping: Shaping,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Vibration {
    /// Left grip, % (the app offers 0/25/50/75/100).
    pub left: u8,
    pub right: u8,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Macros {
    pub l4: Macro,
    pub r4: Macro,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MotionSet {
    pub aim: Motion,
    pub tilt: Motion,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    /// 250 / 500 / 1000 (Hz)
    pub report_rate: String,
    pub vibration: Vibration,
    /// A/B and X/Y swapped (the on-pad "hold M + A 2 s" switch). Not in
    /// GameSir Connect. Defaults to off when missing from older files.
    #[serde(default)]
    pub swap_abxy: bool,
    pub left_stick: Stick,
    pub right_stick: Stick,
    pub lt: Trigger,
    pub rt: Trigger,
    pub buttons: BTreeMap<String, Button>,
    pub macros: Macros,
    pub motion: MotionSet,
}

// ---------------------------------------------------------------- layout

const VIB_L: usize = 32;
const VIB_R: usize = 33;
const SWAP_ABXY: usize = 44;
const REPORT: usize = 46;
const LEFT_STICK: usize = 550;
const RIGHT_STICK: usize = 582;
const LT: usize = 494;
const RT: usize = 522;
const AIM: usize = 614;
const TILT: usize = 647;
const L4: usize = 176;
const R4: usize = 335;
const MACRO_LEN: usize = 152;
/// Actions that fit in the 152-byte macro area (4 header bytes + 5 per action).
pub const MAX_MACRO_ACTIONS: usize = (MACRO_LEN - 4) / 5;

/// Buttons with a 7-byte slot at 64 + (code - 1) * 7, plus L4 / R4.
pub const BUTTONS: &[(&str, usize)] = &[
    ("up", 64), ("down", 71), ("left", 78), ("right", 85),
    ("lb", 92), ("rb", 99), ("l3", 106), ("r3", 113),
    ("a", 120), ("b", 127), ("x", 134), ("y", 141),
    ("home", 148), ("view", 155), ("menu", 162), ("share", 169),
    ("l4", L4), ("r4", R4),
];

// ---------------------------------------------------------------- decode

fn curve(b: &[u8], at: usize) -> Curve {
    // at = preset byte
    let mut points = [[0u8; 2]; 5];
    for (i, p) in points.iter_mut().enumerate() {
        *p = [b[at + 2 + i * 2], b[at + 3 + i * 2]];
    }
    Curve { preset: enum_name(b[at], CURVE_PRESET), strength: b[at + 1], points }
}

fn shaping(b: &[u8], c: usize) -> Shaping {
    // c = "core" start: stick base + 2, motion base + 3
    Shaping {
        deadzone: Range { initial: b[c + 1], max: b[c + 2] },
        anti_deadzone: Range { initial: b[c + 3], max: b[c + 4] },
        curve: curve(b, c + 6),
        invert_x: b[c + 19] != 0,
        invert_y: b[c + 20] != 0,
        xy_scale: b[c + 21],
        mouse_dpi: b[c + 22],
        output: enum_name(b[c + 23], OUTPUT),
        direction_keys: DirectionKeys {
            up: keys::name(b[c + 25]),
            down: keys::name(b[c + 26]),
            left: keys::name(b[c + 27]),
            right: keys::name(b[c + 28]),
            centre: keys::name(b[c + 29]),
        },
    }
}

fn trigger(b: &[u8], t: usize) -> Trigger {
    Trigger {
        deadzone: Range { initial: b[t + 3], max: b[t + 4] },
        anti_deadzone: Range { initial: b[t + 5], max: b[t + 6] },
        hair_trigger: HairTrigger { mode: enum_name(b[t + 12], HAIR_MODE), initial: b[t + 13], max: b[t + 14] },
        curve: curve(b, t + 16),
    }
}

fn button(b: &[u8], s: usize) -> Button {
    let map = if b[s + 2] != 0 {
        b[s + 3..s + 6].iter().filter(|c| **c != 0).map(|c| keys::name(*c)).collect()
    } else {
        Vec::new()
    };
    Button { turbo: b[s] != 0, turbo_hz: b[s + 1], map, continuous: b[s + 6] != 0 }
}

fn macro_(b: &[u8], m: usize) -> Macro {
    let flags = b[m];
    let count = (b[m + 3] as usize).min(MAX_MACRO_ACTIONS);
    let actions = (0..count)
        .map(|i| {
            let a = m + 4 + i * 5;
            MacroAction {
                key: keys::name(b[a]),
                hold_ms: u16::from_be_bytes([b[a + 1], b[a + 2]]),
                gap_ms: u16::from_be_bytes([b[a + 3], b[a + 4]]),
            }
        })
        .collect();
    Macro { enabled: flags & 1 != 0, long_press: flags & 2 != 0, repeat: flags & 4 != 0, actions }
}

fn motion(b: &[u8], m: usize) -> Motion {
    Motion {
        activate: enum_name(b[m], ACTIVATE),
        activate_button: keys::name(b[m + 1]),
        x_axis: enum_name(b[m + 2], X_AXIS),
        shaping: shaping(b, m + 3),
    }
}

impl Profile {
    pub fn decode(b: &[u8]) -> Result<Profile, Error> {
        if b.len() != PROFILE_LEN {
            return Err(Error::Length { expected: PROFILE_LEN, got: b.len() });
        }
        Ok(Profile {
            report_rate: enum_name(b[REPORT], REPORT_RATE),
            vibration: Vibration { left: b[VIB_L], right: b[VIB_R] },
            swap_abxy: b[SWAP_ABXY] != 0,
            left_stick: Stick { trajectory: enum_name(b[LEFT_STICK + 1], TRAJECTORY), shaping: shaping(b, LEFT_STICK + 2) },
            right_stick: Stick { trajectory: enum_name(b[RIGHT_STICK + 1], TRAJECTORY), shaping: shaping(b, RIGHT_STICK + 2) },
            lt: trigger(b, LT),
            rt: trigger(b, RT),
            buttons: BUTTONS.iter().map(|(n, s)| (n.to_string(), button(b, *s))).collect(),
            macros: Macros { l4: macro_(b, L4 + 7), r4: macro_(b, R4 + 7) },
            motion: MotionSet { aim: motion(b, AIM), tilt: motion(b, TILT) },
        })
    }

    /// Write these settings into a copy of `base` (the record's current bytes).
    pub fn encode(&self, base: &[u8]) -> Result<Vec<u8>, Error> {
        let old = Profile::decode(base)?;
        let mut b = base.to_vec();
        b[REPORT] = enum_code("report_rate", &self.report_rate, REPORT_RATE)?;
        b[VIB_L] = pct("vibration.left", self.vibration.left)?;
        b[VIB_R] = pct("vibration.right", self.vibration.right)?;
        if self.swap_abxy != old.swap_abxy {
            b[SWAP_ABXY] = self.swap_abxy as u8; // only touch it when it changes
        }
        for (name, base_off, new, prev) in [
            ("left_stick", LEFT_STICK, &self.left_stick, &old.left_stick),
            ("right_stick", RIGHT_STICK, &self.right_stick, &old.right_stick),
        ] {
            b[base_off + 1] = enum_code(&format!("{name}.trajectory"), &new.trajectory, TRAJECTORY)?;
            put_shaping(&mut b, base_off + 2, name, &new.shaping, &prev.shaping)?;
        }
        for (name, t, new) in [("lt", LT, &self.lt), ("rt", RT, &self.rt)] {
            b[t + 3] = pct(&format!("{name}.deadzone.initial"), new.deadzone.initial)?;
            b[t + 4] = pct(&format!("{name}.deadzone.max"), new.deadzone.max)?;
            b[t + 5] = pct(&format!("{name}.anti_deadzone.initial"), new.anti_deadzone.initial)?;
            b[t + 6] = pct(&format!("{name}.anti_deadzone.max"), new.anti_deadzone.max)?;
            b[t + 12] = enum_code(&format!("{name}.hair_trigger.mode"), &new.hair_trigger.mode, HAIR_MODE)?;
            b[t + 13] = pct(&format!("{name}.hair_trigger.initial"), new.hair_trigger.initial)?;
            b[t + 14] = pct(&format!("{name}.hair_trigger.max"), new.hair_trigger.max)?;
            put_curve(&mut b, t + 16, &format!("{name}.curve"), &new.curve)?;
        }
        for &(name, slot) in BUTTONS {
            let field = format!("buttons.{name}");
            let new = self.buttons.get(name).ok_or_else(|| Error::Missing(field.clone()))?;
            let prev = &old.buttons[name];
            b[slot] = new.turbo as u8;
            b[slot + 1] = new.turbo_hz;
            b[slot + 6] = new.continuous as u8;
            if new.map != prev.map {
                if new.map.len() > 3 {
                    return Err(Error::Invalid { field: format!("{field}.map"), value: format!("{:?}", new.map), expected: "up to 3 targets".into() });
                }
                b[slot + 2] = (!new.map.is_empty()) as u8;
                for i in 0..3 {
                    b[slot + 3 + i] = match new.map.get(i) {
                        Some(k) => key_code(&format!("{field}.map"), k)?,
                        None => 0,
                    };
                }
            }
        }
        if let Some(extra) = self.buttons.keys().find(|k| !BUTTONS.iter().any(|(n, _)| n == k)) {
            return Err(Error::Invalid { field: "buttons".into(), value: extra.clone(), expected: BUTTONS.iter().map(|(n, _)| *n).collect::<Vec<_>>().join(", ") });
        }
        for (name, m, new, prev) in [("l4", L4 + 7, &self.macros.l4, &old.macros.l4), ("r4", R4 + 7, &self.macros.r4, &old.macros.r4)] {
            if new != prev {
                put_macro(&mut b, m, &format!("macros.{name}"), new, prev)?;
            }
        }
        for (name, m, new, prev) in [("aim", AIM, &self.motion.aim, &old.motion.aim), ("tilt", TILT, &self.motion.tilt, &old.motion.tilt)] {
            let f = format!("motion.{name}");
            b[m] = enum_code(&format!("{f}.activate"), &new.activate, ACTIVATE)?;
            b[m + 1] = key_code(&format!("{f}.activate_button"), &new.activate_button)?;
            b[m + 2] = enum_code(&format!("{f}.x_axis"), &new.x_axis, X_AXIS)?;
            put_shaping(&mut b, m + 3, &f, &new.shaping, &prev.shaping)?;
        }
        Ok(b)
    }
}

// ---------------------------------------------------------------- encode helpers

fn put_curve(b: &mut [u8], at: usize, f: &str, c: &Curve) -> Result<(), Error> {
    b[at] = enum_code(&format!("{f}.preset"), &c.preset, CURVE_PRESET)?;
    b[at + 1] = pct(&format!("{f}.strength"), c.strength)?;
    for (i, p) in c.points.iter().enumerate() {
        b[at + 2 + i * 2] = p[0];
        b[at + 3 + i * 2] = p[1];
    }
    Ok(())
}

fn put_shaping(b: &mut [u8], c: usize, f: &str, s: &Shaping, prev: &Shaping) -> Result<(), Error> {
    b[c + 1] = pct(&format!("{f}.deadzone.initial"), s.deadzone.initial)?;
    b[c + 2] = pct(&format!("{f}.deadzone.max"), s.deadzone.max)?;
    b[c + 3] = pct(&format!("{f}.anti_deadzone.initial"), s.anti_deadzone.initial)?;
    b[c + 4] = pct(&format!("{f}.anti_deadzone.max"), s.anti_deadzone.max)?;
    put_curve(b, c + 6, &format!("{f}.curve"), &s.curve)?;
    b[c + 19] = s.invert_x as u8;
    b[c + 20] = s.invert_y as u8;
    b[c + 21] = pct(&format!("{f}.xy_scale"), s.xy_scale)?;
    b[c + 22] = s.mouse_dpi;
    b[c + 23] = enum_code(&format!("{f}.output"), &s.output, OUTPUT)?;
    if s.direction_keys != prev.direction_keys {
        let d = &s.direction_keys;
        for (i, (n, k)) in [("up", &d.up), ("down", &d.down), ("left", &d.left), ("right", &d.right), ("centre", &d.centre)].iter().enumerate() {
            b[c + 25 + i] = key_code(&format!("{f}.direction_keys.{n}"), k)?;
        }
    }
    Ok(())
}

fn put_macro(b: &mut [u8], m: usize, f: &str, new: &Macro, prev: &Macro) -> Result<(), Error> {
    if new.actions.len() > MAX_MACRO_ACTIONS {
        return Err(Error::Invalid { field: format!("{f}.actions"), value: new.actions.len().to_string(), expected: format!("at most {MAX_MACRO_ACTIONS} actions") });
    }
    b[m] = (new.enabled as u8) | (new.long_press as u8) << 1 | (new.repeat as u8) << 2;
    if new.actions != prev.actions {
        b[m + 3] = new.actions.len() as u8;
        // Like the app's Clear All: zero the slots that were in use, then write the new ones.
        let used = new.actions.len().max(prev.actions.len());
        b[m + 4..m + 4 + used * 5].fill(0);
        for (i, a) in new.actions.iter().enumerate() {
            let at = m + 4 + i * 5;
            b[at] = key_code(&format!("{f}.actions.{}.key", i + 1), &a.key)?;
            b[at + 1..at + 3].copy_from_slice(&a.hold_ms.to_be_bytes());
            b[at + 3..at + 5].copy_from_slice(&a.gap_ms.to_be_bytes());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const P2: &[u8] = include_bytes!("../tests/fixtures/profile2_capture000.bin");

    #[test]
    fn decodes_capture_000_profile_2() {
        let p = Profile::decode(P2).unwrap();
        assert_eq!(p.report_rate, "1000");
        assert_eq!(p.vibration.left, 75);
        assert!(!p.swap_abxy);
        assert_eq!(p.left_stick.trajectory, "circle");
        assert_eq!(p.left_stick.shaping.deadzone, Range { initial: 10, max: 100 });
        assert_eq!(p.left_stick.shaping.curve.preset, "linear");
        assert_eq!(p.left_stick.shaping.curve.points[2], [128, 128]);
        assert_eq!(p.left_stick.shaping.output, "left_stick");
        assert_eq!(p.lt.deadzone.initial, 5);
        assert_eq!(p.lt.hair_trigger.mode, "off");
        assert_eq!(p.buttons["l4"].map, vec!["lb"]);
        assert_eq!(p.buttons["r4"].map, vec!["r4"]);
        assert!(p.buttons["a"].map.is_empty());
        assert_eq!(p.motion.aim.activate, "off");
        assert_eq!(p.motion.aim.x_axis, "yaw");
    }

    #[test]
    fn round_trip_is_byte_exact() {
        let p = Profile::decode(P2).unwrap();
        assert_eq!(p.encode(P2).unwrap(), P2);
    }

    #[test]
    fn one_change_touches_one_byte() {
        let mut p = Profile::decode(P2).unwrap();
        p.left_stick.shaping.deadzone.initial = 20;
        let b = p.encode(P2).unwrap();
        let changed: Vec<usize> = (0..P2.len()).filter(|i| b[*i] != P2[*i]).collect();
        assert_eq!(changed, vec![553]); // capture 002
        assert_eq!(b[553], 0x14);
    }

    #[test]
    fn remap_and_macro_match_captures() {
        let mut p = Profile::decode(P2).unwrap();
        // capture 060: A remapped to B -> 122-123 = 01 0a
        p.buttons.get_mut("a").unwrap().map = vec!["b".into()];
        // capture 079: L4 macro "A 250 ms, wait 100, B 100 ms"
        p.macros.l4 = Macro {
            enabled: true,
            long_press: false,
            repeat: false,
            actions: vec![
                MacroAction { key: "a".into(), hold_ms: 250, gap_ms: 100 },
                MacroAction { key: "b".into(), hold_ms: 100, gap_ms: 100 },
            ],
        };
        let b = p.encode(P2).unwrap();
        assert_eq!(&b[122..124], &[0x01, 0x0a]);
        assert_eq!(b[183], 0x01);
        assert_eq!(&b[186..197], &[0x02, 0x09, 0x00, 0xfa, 0x00, 0x64, 0x0a, 0x00, 0x64, 0x00, 0x64]);
    }

    #[test]
    fn bad_values_are_refused() {
        let mut p = Profile::decode(P2).unwrap();
        p.left_stick.shaping.output = "joystick".into();
        assert!(p.encode(P2).is_err());
        let mut p = Profile::decode(P2).unwrap();
        p.lt.deadzone.initial = 150;
        assert!(p.encode(P2).is_err());
    }
}

#[cfg(test)]
mod remap_roundtrip {
    use super::*;
    #[test]
    fn a_to_b_round_trips() {
        let base = include_bytes!("../tests/fixtures/profile2_capture000.bin");
        let mut p = Profile::decode(base).unwrap();
        p.buttons.get_mut("a").unwrap().map = vec!["b".into()];
        let b = p.encode(base).unwrap();
        eprintln!("bytes 120..127 = {:02x?}", &b[120..127]);
        let p2 = Profile::decode(&b).unwrap();
        assert_eq!(p2.buttons["a"].map, vec!["b".to_string()]);
        assert_eq!(p2.encode(&b).unwrap(), b, "second encode must not change anything");
    }
}
