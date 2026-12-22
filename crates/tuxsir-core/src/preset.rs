//! Ready-made setups (the `presets/` folder). A preset is a partial profile:
//! it only holds the settings it cares about, in parts that can be loaded
//! separately, and leaves everything else on the controller alone.

use serde::{Deserialize, Serialize};
use toml::{Table, Value};

use crate::lights::Keyframe;
use crate::Error;

const STARTERS: &[(&str, &str)] = &[
    ("shooter", include_str!("../../../presets/shooter.toml")),
    ("racing", include_str!("../../../presets/racing.toml")),
    ("souls", include_str!("../../../presets/souls.toml")),
    ("platformer", include_str!("../../../presets/platformer.toml")),
    ("gyro-aim", include_str!("../../../presets/gyro-aim.toml")),
];

/// Deadzone (%) to start from when there's no health check to go by.
pub const STANDARD_DEADZONE: u8 = 8;
/// Brightness for a light slot that was turned off.
const LIGHTS_ON: i64 = 50;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum PartId {
    Sticks,
    Triggers,
    Gyro,
    Paddles,
    Lights,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Part {
    /// What it does, for people. Not in shared files: the app writes it itself.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// The settings, laid out as in a profile.
    pub set: Table,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Sticks {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// Added to the deadzone each stick needs.
    pub extra_deadzone: u8,
    pub set: Table,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Look {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    pub speed: u8,
    pub keyframes: Vec<Keyframe>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Preset {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub name: String,
    pub about: String,
    /// Shared presets only: the game it's for, and who shared it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    pub sticks: Option<Sticks>,
    pub triggers: Option<Part>,
    pub gyro: Option<Part>,
    pub paddles: Option<Part>,
    pub lights: Option<Look>,
}

/// The deadzone (%) each stick needs, left and right.
pub type Deadzones = [u8; 2];

pub fn starters() -> Vec<Preset> {
    STARTERS.iter().map(|(id, t)| Preset::from_toml(id, t).expect("starter presets are tested")).collect()
}

/// Put `new` over `old`. Everything in `new` must already exist in `old`.
fn overlay(old: &mut Table, new: &Table, path: &str) -> Result<(), Error> {
    for (k, v) in new {
        let here = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
        match (old.get_mut(k), v) {
            (Some(Value::Table(o)), Value::Table(n)) => overlay(o, n, &here)?,
            (Some(Value::Table(_)), _) | (None, _) => return Err(Error::UnknownSetting(here)),
            (Some(o), _) => *o = v.clone(),
        }
    }
    Ok(())
}

fn table(v: &Value) -> Result<Table, Error> {
    v.as_table().cloned().ok_or_else(|| Error::File("not a settings table".into()))
}

impl Preset {
    pub fn from_toml(id: &str, text: &str) -> Result<Preset, Error> {
        let mut p: Preset = toml::from_str(text).map_err(|e| Error::File(e.message().to_string()))?;
        p.id = id.into();
        // Each part may only hold its own settings, so its tick box tells the truth.
        let only = |set: Option<&Table>, allowed: &[&str]| match set.and_then(|s| s.keys().find(|k| !allowed.contains(&k.as_str()))) {
            Some(k) => Err(Error::UnknownSetting(k.clone())),
            None => Ok(()),
        };
        only(p.sticks.as_ref().map(|s| &s.set), &["left_stick", "right_stick"])?;
        only(p.triggers.as_ref().map(|s| &s.set), &["lt", "rt"])?;
        only(p.gyro.as_ref().map(|s| &s.set), &["motion"])?;
        only(p.paddles.as_ref().map(|s| &s.set), &["buttons", "macros"])?;
        only(p.paddles.as_ref().and_then(|s| s.set.get("buttons")?.as_table()), &["l4", "r4"])?;
        Ok(p)
    }

    /// The profile `now` with the chosen parts of this preset put over it.
    pub fn over_profile(&self, now: &Value, parts: &[PartId], need: Deadzones) -> Result<Value, Error> {
        let mut t = table(now)?;
        if let (true, Some(s)) = (parts.contains(&PartId::Sticks), &self.sticks) {
            overlay(&mut t, &s.set, "")?;
            for (stick, need) in [("left_stick", need[0]), ("right_stick", need[1])] {
                if s.set.contains_key(stick) {
                    let dz = need.saturating_add(s.extra_deadzone).min(100) as i64;
                    let set: Table = toml::from_str(&format!("{stick}.deadzone.initial = {dz}")).expect("valid");
                    overlay(&mut t, &set, "")?;
                }
            }
        }
        for (id, part) in [(PartId::Triggers, &self.triggers), (PartId::Gyro, &self.gyro), (PartId::Paddles, &self.paddles)] {
            if let (true, Some(p)) = (parts.contains(&id), part) {
                overlay(&mut t, &p.set, "")?;
            }
        }
        Ok(Value::Table(t))
    }

    /// The lights `now` with this preset's look in the slot that's showing.
    /// Brightness stays, unless the slot was off.
    pub fn over_lights(&self, now: &Value) -> Result<Value, Error> {
        let mut t = table(now)?;
        let Some(look) = &self.lights else { return Ok(Value::Table(t)) };
        let active = t.get("active_slot").and_then(Value::as_integer).unwrap_or(1).max(1) as usize - 1;
        let slot = t
            .get_mut("slots")
            .and_then(|s| s.as_array_mut()?.get_mut(active)?.as_table_mut())
            .ok_or_else(|| Error::Missing("slots".into()))?;
        slot.insert("speed".into(), Value::Integer(look.speed as i64));
        slot.insert("keyframes".into(), Value::try_from(&look.keyframes).map_err(|e| Error::File(e.to_string()))?);
        if slot.get("brightness").and_then(Value::as_integer) == Some(0) {
            slot.insert("brightness".into(), Value::Integer(LIGHTS_ON));
        }
        Ok(Value::Table(t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{decode, encode, settings, Record};
    use PartId::*;

    const P: &[u8] = include_bytes!("../tests/fixtures/profile2_capture000.bin");
    const L: &[u8] = include_bytes!("../tests/fixtures/lights_capture000.bin");
    const REC: Record = Record::Profile(2);

    fn get(id: &str) -> Preset {
        starters().into_iter().find(|p| p.id == id).unwrap()
    }
    /// Through real record bytes and back, as it would be on the controller.
    fn loaded(p: &Preset, base: &[u8], parts: &[PartId], need: Deadzones) -> (Vec<String>, Value) {
        let now = decode(REC, base).unwrap();
        let want = p.over_profile(&now, parts, need).unwrap();
        let got = decode(REC, &encode(REC, base, &want).unwrap()).unwrap();
        assert_eq!(got, want, "{}", p.id);
        let ch = settings::changes(&now, &got);
        assert!(ch.iter().all(|c| c.confirmed), "{}: unconfirmed setting", p.id);
        (ch.into_iter().map(|c| c.path).collect(), got)
    }
    fn at(v: &Value, path: &str) -> String {
        settings::get(v, path).unwrap().to_string()
    }

    #[test]
    fn every_starter_loads_and_each_part_only_touches_its_own() {
        for p in starters() {
            for (part, mine) in [(Sticks, &["left_stick.", "right_stick."][..]), (Triggers, &["lt.", "rt."]), (Gyro, &["motion."]), (Paddles, &["buttons.l4.", "buttons.r4.", "macros."])] {
                let (paths, _) = loaded(&p, P, &[part], [8, 8]);
                assert!(paths.iter().all(|c| mine.iter().any(|m| c.starts_with(m))), "{} {part:?}: {paths:?}", p.id);
            }
            loaded(&p, P, &[Sticks, Triggers, Gyro, Paddles], [8, 8]);
            assert!(loaded(&p, P, &[Lights], [8, 8]).0.is_empty());
        }
    }

    #[test]
    fn curves_never_go_backwards() {
        for p in starters() {
            assert!([p.sticks.as_ref().map(|s| &s.text), p.gyro.as_ref().map(|s| &s.text), p.triggers.as_ref().map(|s| &s.text), p.lights.as_ref().map(|s| &s.text)].iter().all(|t| t.is_some_and(|t| !t.is_empty())));
            let (_, v) = loaded(&p, P, &[Sticks, Triggers, Gyro], [8, 8]);
            for c in ["left_stick.curve", "right_stick.curve", "lt.curve", "rt.curve", "motion.aim.curve"] {
                let c: crate::profile::Curve = settings::get(&v, c).unwrap().try_into().unwrap();
                assert!(c.points.windows(2).all(|w| w[0][0] <= w[1][0] && w[0][1] <= w[1][1]), "{}", p.id);
            }
        }
    }

    #[test]
    fn deadzone_follows_the_health_check() {
        let (_, v) = loaded(&get("souls"), P, &[Sticks], [8, 5]);
        assert_eq!((at(&v, "left_stick.deadzone.initial"), at(&v, "right_stick.deadzone.initial")), ("12".into(), "9".into()));
        let (_, v) = loaded(&get("racing"), P, &[Sticks], [5, 30]);
        assert_eq!((at(&v, "left_stick.deadzone.initial"), at(&v, "right_stick.deadzone.initial")), ("5".into(), "10".into()));
    }

    #[test]
    fn personal_settings_and_other_buttons_stay() {
        let mut now = decode(REC, P).unwrap();
        for (path, v) in [("right_stick.invert_y", Value::Boolean(true)), ("left_stick.xy_scale", Value::Integer(60)), ("vibration.left", Value::Integer(25))] {
            let mut keys: Vec<&str> = path.split('.').collect();
            let last = keys.pop().unwrap();
            let mut t = now.as_table_mut().unwrap();
            for k in keys {
                t = t.get_mut(k).unwrap().as_table_mut().unwrap();
            }
            t.insert(last.into(), v);
        }
        let base = encode(REC, P, &now).unwrap();
        for p in starters() {
            let (_, v) = loaded(&p, &base, &[Sticks, Triggers, Gyro, Paddles], [8, 8]);
            for path in ["right_stick.invert_y", "left_stick.xy_scale", "vibration", "buttons.a", "report_rate"] {
                assert_eq!(at(&v, path), at(&now, path), "{} {path}", p.id);
            }
        }
    }

    #[test]
    fn lights_go_into_the_slot_thats_showing() {
        let now = decode(Record::Lights, L).unwrap();
        for p in starters() {
            let want = p.over_lights(&now).unwrap();
            let got = decode(Record::Lights, &encode(Record::Lights, L, &want).unwrap()).unwrap();
            assert_eq!(got, want);
            let active = at(&now, "active_slot");
            let ch = settings::changes(&now, &got);
            assert!(!ch.is_empty() && ch.iter().all(|c| c.confirmed && c.path.starts_with(&format!("slots.{active}."))), "{}", p.id);
            assert_ne!(at(&got, &format!("slots.{active}.brightness")), "0");
        }
    }

    #[test]
    fn a_part_cant_hide_other_settings() {
        let t = |s: &str| Preset::from_toml("x", &format!("name = 'X'\nabout = ''\n{s}"));
        assert!(t("[gyro]\ntext = ''\nset = { vibration = { left = 0 } }").is_err());
        assert!(t("[paddles]\ntext = ''\nset = { buttons = { a = { turbo = true } } }").is_err());
        let typo = t("[triggers]\ntext = ''\nset = { lt = { deadzoen = 1 } }").unwrap();
        assert!(typo.over_profile(&decode(REC, P).unwrap(), &[Triggers], [8, 8]).is_err());
    }
}
