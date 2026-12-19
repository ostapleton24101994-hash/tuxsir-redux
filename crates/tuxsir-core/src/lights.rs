//! The lighting record (record 0x20, 635 bytes). See PROTOCOL.md.

use serde::{Deserialize, Serialize};

use crate::protocol::LIGHTS_LEN;
use crate::Error;

const ACTIVE_SLOT: usize = 0;
const SLOT_BASE: usize = 1;
const SLOT_STRIDE: usize = 124;
const AUDIO_REACTIVE: usize = 621;
const PICK_UP_TO_WAKE: usize = 626;
const SLEEP_MINUTES: usize = 627;
/// A slot is 124 bytes: 4 header + 8 keyframes of 15 (Rainbow preset uses 8, capture 113).
pub const MAX_KEYFRAMES: usize = 8;
const KEYFRAME_LEN: usize = 15;
/// Position of each LED's colour inside a keyframe (LED 1, 2, 3, 4).
/// The keyframe holds five colours in the order LED1, LED3, hidden, LED2, LED4.
const LED_POS: [usize; 4] = [0, 3, 1, 4];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Keyframe {
    /// Left.
    pub led1: String,
    /// Top / home.
    pub led2: String,
    /// Right.
    pub led3: String,
    /// Bottom.
    pub led4: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Slot {
    /// 1-20 as the app shows it (stored as 20 - speed).
    pub speed: u8,
    /// 0-100.
    pub brightness: u8,
    /// 1-8 keyframes; the pad cycles through them. One keyframe = a solid look.
    pub keyframes: Vec<Keyframe>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Lights {
    /// Animation slot playing now, 1-4 (I-IV).
    pub active_slot: u8,
    pub audio_reactive: bool,
    pub pick_up_to_wake: bool,
    /// Lights sleep after this many minutes without input.
    pub sleep_minutes: u8,
    pub slots: Vec<Slot>,
}

fn colour(b: &[u8]) -> String {
    format!("#{:02x}{:02x}{:02x}", b[0], b[1], b[2])
}

fn parse_colour(field: &str, s: &str) -> Result<[u8; 3], Error> {
    let h = s.trim().trim_start_matches('#');
    let bad = || Error::Invalid { field: field.into(), value: s.into(), expected: "a colour like #ff8800".into() };
    if h.len() != 6 {
        return Err(bad());
    }
    let mut out = [0u8; 3];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(&h[i * 2..i * 2 + 2], 16).map_err(|_| bad())?;
    }
    Ok(out)
}

fn slot_at(i: usize) -> usize {
    SLOT_BASE + i * SLOT_STRIDE
}

impl Lights {
    pub fn decode(b: &[u8]) -> Result<Lights, Error> {
        if b.len() != LIGHTS_LEN {
            return Err(Error::Length { expected: LIGHTS_LEN, got: b.len() });
        }
        let slots = (0..4)
            .map(|i| {
                let s = slot_at(i);
                let count = (b[s] as usize).min(MAX_KEYFRAMES);
                let keyframes = (0..count)
                    .map(|k| {
                        let kf = s + 4 + k * KEYFRAME_LEN;
                        let led = |n: usize| colour(&b[kf + LED_POS[n] * 3..]);
                        Keyframe { led1: led(0), led2: led(1), led3: led(2), led4: led(3) }
                    })
                    .collect();
                Slot { speed: 20u8.saturating_sub(b[s + 2]), brightness: b[s + 3], keyframes }
            })
            .collect();
        Ok(Lights {
            active_slot: b[ACTIVE_SLOT] + 1,
            audio_reactive: b[AUDIO_REACTIVE] != 0,
            pick_up_to_wake: b[PICK_UP_TO_WAKE] != 0,
            sleep_minutes: b[SLEEP_MINUTES],
            slots,
        })
    }

    pub fn encode(&self, base: &[u8]) -> Result<Vec<u8>, Error> {
        let old = Lights::decode(base)?;
        let mut b = base.to_vec();
        if !(1..=4).contains(&self.active_slot) {
            return Err(Error::Invalid { field: "lights.active_slot".into(), value: self.active_slot.to_string(), expected: "1-4".into() });
        }
        if self.slots.len() != 4 {
            return Err(Error::Invalid { field: "lights.slots".into(), value: self.slots.len().to_string(), expected: "exactly 4 slots".into() });
        }
        b[ACTIVE_SLOT] = self.active_slot - 1;
        b[AUDIO_REACTIVE] = self.audio_reactive as u8;
        b[PICK_UP_TO_WAKE] = self.pick_up_to_wake as u8;
        b[SLEEP_MINUTES] = self.sleep_minutes;
        for (i, (new, prev)) in self.slots.iter().zip(&old.slots).enumerate() {
            let f = format!("lights.slots.{}", i + 1);
            let s = slot_at(i);
            if new.speed != prev.speed {
                if !(1..=20).contains(&new.speed) {
                    return Err(Error::Invalid { field: format!("{f}.speed"), value: new.speed.to_string(), expected: "1-20".into() });
                }
                b[s + 2] = 20 - new.speed;
            }
            if new.brightness > 100 {
                return Err(Error::Invalid { field: format!("{f}.brightness"), value: new.brightness.to_string(), expected: "0-100".into() });
            }
            b[s + 3] = new.brightness;
            if new.keyframes != prev.keyframes {
                if new.keyframes.is_empty() || new.keyframes.len() > MAX_KEYFRAMES {
                    return Err(Error::Invalid { field: format!("{f}.keyframes"), value: new.keyframes.len().to_string(), expected: "1-8 keyframes".into() });
                }
                b[s] = new.keyframes.len() as u8;
                for (k, kf) in new.keyframes.iter().enumerate() {
                    let at = s + 4 + k * KEYFRAME_LEN;
                    for (n, c) in [&kf.led1, &kf.led2, &kf.led3, &kf.led4].iter().enumerate() {
                        let rgb = parse_colour(&format!("{f}.keyframes.{}.led{}", k + 1, n + 1), c)?;
                        b[at + LED_POS[n] * 3..at + LED_POS[n] * 3 + 3].copy_from_slice(&rgb);
                    }
                }
            }
        }
        Ok(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const L: &[u8] = include_bytes!("../tests/fixtures/lights_capture000.bin");

    #[test]
    fn decodes_capture_000() {
        let l = Lights::decode(L).unwrap();
        assert_eq!(l.active_slot, 1);
        assert_eq!(l.sleep_minutes, 10);
        assert!(l.pick_up_to_wake);
        assert!(!l.audio_reactive);
        assert_eq!(l.slots[0].brightness, 0);
        assert_eq!(l.slots[0].speed, 1); // stored 0x13
        assert_eq!(l.slots[1].keyframes.len(), 5); // Flow
        assert_eq!(l.slots[1].keyframes[0].led1, "#00ff00");
        assert_eq!(l.slots[1].keyframes[0].led2, "#ff0000");
        assert_eq!(l.slots[1].keyframes[0].led3, "#ffff00");
        assert_eq!(l.slots[1].keyframes[0].led4, "#ff0000");
    }

    #[test]
    fn round_trip_is_byte_exact() {
        assert_eq!(Lights::decode(L).unwrap().encode(L).unwrap(), L);
    }

    #[test]
    fn edits_land_where_the_captures_say() {
        let mut l = Lights::decode(L).unwrap();
        l.slots[1].brightness = 50; // capture 096 pattern: slot II +3 = offset 128
        l.slots[1].keyframes[0].led3 = "#ffffff".into(); // capture 103: offset 134
        l.slots[1].speed = 5; // capture 098: stored 0x0f
        let b = l.encode(L).unwrap();
        assert_eq!(b[128], 50);
        assert_eq!(&b[132..135], &[0xff, 0xff, 0xff]);
        assert_eq!(b[127], 0x0f);
        let changed = (0..L.len()).filter(|i| b[*i] != L[*i]).count();
        assert_eq!(changed, 3); // brightness, speed, one colour byte (132-133 were already ff)
    }

    #[test]
    fn eight_keyframes_like_rainbow() {
        // Capture 113: Rainbow writes 8 one-colour keyframes into slot I.
        let mut l = Lights::decode(L).unwrap();
        let cols = ["ff0000", "ffa500", "ffff00", "00ff00", "00ffff", "0000ff", "ff00ff", "ff0000"];
        l.slots[0].keyframes = cols.iter().map(|c| { let c = format!("#{c}"); Keyframe { led1: c.clone(), led2: c.clone(), led3: c.clone(), led4: c } }).collect();
        let b = l.encode(L).unwrap();
        assert_eq!(b[1], 8);
        // keyframe 8, LED 1 (left) at slot + 4 + 7 * 15 = offset 110; LED 4 (bottom) at 122
        assert_eq!(&b[110..113], &[0xff, 0, 0]);
        assert_eq!(&b[122..125], &[0xff, 0, 0]);
        assert_eq!(&b[5 + 15 * 6..5 + 15 * 6 + 3], &[0xff, 0, 0xff]); // keyframe 7 magenta
        assert_eq!(Lights::decode(&b).unwrap().slots[0].keyframes.len(), 8);
        assert_eq!(b[125], L[125], "slot II untouched");
    }
}
