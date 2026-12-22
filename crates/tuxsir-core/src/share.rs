//! Presets people share: making one from a profile, describing it from its
//! real settings, and the check every shared one has to pass.
//!
//! A shared preset may only use controller buttons. Keyboard keys, mouse
//! buttons and macros could make a paddle type into someone else's computer.

use serde::Serialize;
use toml::{Table, Value};

use crate::lights::Keyframe;
use crate::preset::{Deadzones, Look, Part, PartId, Preset, Sticks};
use crate::profile::{Button, Curve, Motion, MotionSet, Profile, Trigger};
use crate::{decode, encode, keys, settings, Error, Record};

const COMMUNITY: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/community.rs"));
const FIXTURE: &[u8] = include_bytes!("../tests/fixtures/profile2_capture000.bin");
const REC: Record = Record::Profile(2);

/// The shared presets that came with this version.
pub fn community() -> Vec<Preset> {
    COMMUNITY.iter().map(|(id, t)| from_shared(&format!("community/{id}"), t).expect("shared presets are tested")).collect()
}

fn from_shared(id: &str, text: &str) -> Result<Preset, Error> {
    let mut p = Preset::from_toml(id, text)?;
    check(&p)?;
    describe(&mut p)?;
    Ok(p)
}

// ------------------------------------------------------------ descriptions

/// Height of the curve at `x` (0-255), following its joined-up points.
fn height(c: &Curve, x: f32) -> f32 {
    for w in c.points.windows(2) {
        let [(x0, y0), (x1, y1)] = [w[0], w[1]].map(|p| (p[0] as f32, p[1] as f32));
        if x <= x1 {
            return if x1 > x0 { y0 + (y1 - y0) * (x - x0) / (x1 - x0) } else { y1 };
        }
    }
    255.0
}

/// What a curve feels like, from its points (the preset name could be wrong).
fn curve(c: &Curve, start: &str) -> String {
    let (low, high) = (height(c, 64.0) / 64.0, (255.0 - height(c, 191.0)) / 64.0);
    match (low, high) {
        (l, _) if l < 0.85 => format!("gentle {start}"),
        (l, _) if l > 1.15 => format!("quick {start}"),
        (_, h) if (0.85..=1.15).contains(&h) => "even all the way".into(),
        _ => "its own curve".into(),
    }
}

/// "Both: x", or "Left: x. Right: y".
fn pair(names: [&str; 2], text: [String; 2]) -> String {
    let [a, b] = text;
    if a == b { format!("Both: {a}") } else { format!("{}: {a}. {}: {b}", names[0], names[1]) }
}

fn key(name: &str) -> String {
    match name {
        "up" | "down" | "left" | "right" => format!("D-pad {name}"),
        "view" | "menu" | "share" | "home" => name[..1].to_uppercase() + &name[1..],
        n => n.to_uppercase(),
    }
}

fn sticks_text(p: &Profile, set: &Table) -> String {
    let one = |s: &crate::profile::Stick| {
        let mut t = curve(&s.shaping.curve, "near the centre");
        if s.shaping.deadzone.max < 100 {
            t += &format!(", full speed at {}%", s.shaping.deadzone.max);
        }
        if s.shaping.anti_deadzone.initial > 0 {
            t += &format!(", anti-deadzone {}%", s.shaping.anti_deadzone.initial);
        }
        if s.shaping.anti_deadzone.max < 100 {
            t += &format!(", never above {}%", s.shaping.anti_deadzone.max);
        }
        if s.trajectory == "raw" {
            t += ", raw range";
        }
        t
    };
    match (set.contains_key("left_stick"), set.contains_key("right_stick")) {
        (true, false) => format!("Left: {}", one(&p.left_stick)),
        (false, true) => format!("Right: {}", one(&p.right_stick)),
        _ => pair(["Left", "Right"], [one(&p.left_stick), one(&p.right_stick)]),
    }
}

fn triggers_text(p: &Profile, set: &Table) -> String {
    let one = |t: &Trigger| {
        let mut s = match t.hair_trigger.mode.as_str() {
            "off" => "no hair trigger".to_string(),
            m => format!("{m} hair trigger ({}–{}%)", t.hair_trigger.initial, t.hair_trigger.max),
        };
        s += &format!(", works from {} to {}%, {}", t.deadzone.initial, t.deadzone.max, curve(&t.curve, "at the start"));
        if t.anti_deadzone.initial > 0 {
            s += &format!(", anti-deadzone {}%", t.anti_deadzone.initial);
        }
        if t.anti_deadzone.max < 100 {
            s += &format!(", never above {}%", t.anti_deadzone.max);
        }
        s
    };
    match (set.contains_key("lt"), set.contains_key("rt")) {
        (true, false) => format!("LT: {}", one(&p.lt)),
        (false, true) => format!("RT: {}", one(&p.rt)),
        _ => pair(["LT", "RT"], [one(&p.lt), one(&p.rt)]),
    }
}

fn gyro_text(p: &Profile) -> String {
    let one = |m: &Motion, what: &str| {
        let out = match m.shaping.output.as_str() {
            "left_stick" => "the left stick",
            "right_stick" => "the right stick",
            "mouse" => "the mouse",
            _ => "direction buttons",
        };
        let b = key(&m.activate_button);
        let when = match m.activate.as_str() {
            "off" => return None,
            "hold" => format!("while you hold {b}"),
            "toggle" => format!("after you press {b}"),
            _ => "all the time".into(),
        };
        Some(format!("{what} moves {out} {when}"))
    };
    let on: Vec<String> = [one(&p.motion.aim, "Aim"), one(&p.motion.tilt, "Tilt")].into_iter().flatten().collect();
    if on.is_empty() { "Off".into() } else { on.join(". ") }
}

fn paddles_text(p: &Profile, set: &Table) -> String {
    let has = |n: &str| set.get("buttons").and_then(|b| b.get(n)).is_some();
    ["l4", "r4"]
        .into_iter()
        .filter(|n| has(n))
        .map(|n| {
            let b = &p.buttons[n];
            let mut t = if b.map.is_empty() { format!("{} not remapped", key(n)) } else { format!("{} is {}", key(n), b.map.iter().map(|k| key(k)).collect::<Vec<_>>().join(" + ")) };
            if b.turbo {
                t += &format!(", turbo {} a second", b.turbo_hz);
            }
            if b.continuous {
                t += ", stays pressed until you press again";
            }
            t
        })
        .collect::<Vec<_>>()
        .join(". ")
}

const LIGHTS_TEXT: &str = "One steady colour";

/// Write each part's text from what it really does.
fn describe(p: &mut Preset) -> Result<(), Error> {
    // Over a known profile, only to read the settings back with names.
    let base = decode(REC, FIXTURE)?;
    let all = [PartId::Sticks, PartId::Triggers, PartId::Gyro, PartId::Paddles];
    let v = p.over_profile(&base, &all, [0, 0])?;
    let v = decode(REC, &encode(REC, FIXTURE, &v)?)?; // refuses values out of range
    let full: Profile = v.try_into().map_err(|e: toml::de::Error| Error::File(e.message().to_string()))?;
    if let Some(s) = &mut p.sticks {
        s.text = sticks_text(&full, &s.set);
    }
    if let Some(s) = &mut p.triggers {
        s.text = triggers_text(&full, &s.set);
    }
    if let Some(s) = &mut p.gyro {
        s.text = gyro_text(&full);
    }
    if let Some(s) = &mut p.paddles {
        s.text = paddles_text(&full, &s.set);
    }
    if let Some(l) = &mut p.lights {
        l.text = LIGHTS_TEXT.into();
    }
    Ok(())
}

// ------------------------------------------------------------ the check

fn refuse(field: &str, value: impl Into<String>, expected: &str) -> Error {
    Error::Invalid { field: field.into(), value: value.into(), expected: expected.into() }
}

/// A button on the controller itself (or nothing), not a key or the mouse.
fn is_button(name: &str) -> bool {
    matches!(keys::code(name), Some(0..=20 | 255))
}

fn line(field: &str, s: &str, max: usize) -> Result<(), Error> {
    if s.trim().is_empty() || s.trim() != s || s.chars().count() > max || s.chars().any(char::is_control) {
        return Err(refuse(field, s, &format!("one line of up to {max} letters")));
    }
    Ok(())
}

/// Walk the settings: controller buttons only, and no raw codes.
fn safe(path: &str, v: &Value) -> Result<(), Error> {
    match v {
        Value::Table(t) => t.iter().try_for_each(|(k, v)| safe(&format!("{path}.{k}"), v)),
        Value::Array(a) => a.iter().try_for_each(|v| safe(path, v)),
        Value::String(s) if s.trim().to_ascii_lowercase().starts_with("0x") => Err(refuse(path, s, "a name, not a raw code")),
        Value::String(s) if (path.ends_with(".map") || path.contains(".direction_keys.") || path.ends_with(".activate_button")) && !is_button(s) => {
            Err(refuse(path, s, "a button on the controller"))
        }
        Value::Boolean(true) if path.contains(".macros.") => Err(refuse(path, "true", "no macros")),
        _ => Ok(()),
    }
}

/// The settings each part of a shared preset may hold (`*` = one step).
/// Personal ones like inversion aren't here, so they always stay.
const MAY_HOLD: &[&str] = &[
    "sticks.*_stick.trajectory", "sticks.*_stick.deadzone.max", "sticks.*_stick.anti_deadzone.*", "sticks.*_stick.curve.*",
    "triggers.*.deadzone.*", "triggers.*.anti_deadzone.*", "triggers.*.hair_trigger.*", "triggers.*.curve.*",
    "gyro.motion.*.activate", "gyro.motion.*.activate_button", "gyro.motion.*.x_axis", "gyro.motion.*.output", "gyro.motion.*.deadzone.*",
    "gyro.motion.*.anti_deadzone.*", "gyro.motion.*.curve.*", "gyro.motion.*.xy_scale", "gyro.motion.*.mouse_dpi", "gyro.motion.*.direction_keys.*",
    "paddles.buttons.*.map", "paddles.buttons.*.turbo", "paddles.buttons.*.turbo_hz", "paddles.buttons.*.continuous", "paddles.macros.*.enabled",
];

fn may_hold(path: &str) -> bool {
    let s: Vec<&str> = path.split('.').collect();
    MAY_HOLD.iter().any(|p| {
        let p: Vec<&str> = p.split('.').collect();
        p.len() == s.len() && p.iter().zip(&s).all(|(p, s)| p.strip_prefix('*').map_or(p == s, |end| s.ends_with(end)))
    })
}

/// Is this fit to share?
pub fn check(p: &Preset) -> Result<(), Error> {
    line("name", &p.name, 40)?;
    line("about", &p.about, 100)?;
    line("game", p.game.as_deref().ok_or_else(|| Error::Missing("game".into()))?, 40)?;
    if let Some(by) = &p.by {
        line("by", by, 40)?;
    }
    for (name, set) in [("sticks", p.sticks.as_ref().map(|s| &s.set)), ("triggers", p.triggers.as_ref().map(|s| &s.set)), ("gyro", p.gyro.as_ref().map(|s| &s.set)), ("paddles", p.paddles.as_ref().map(|s| &s.set))] {
        let Some(set) = set else { continue };
        safe(name, &Value::Table(set.clone()))?;
        for (path, v) in settings::flatten(&Value::Table(set.clone())) {
            let path = format!("{name}.{path}");
            if !may_hold(&path) {
                return Err(Error::UnknownSetting(path));
            }
            if path.ends_with(".turbo_hz") && v.as_integer().is_none_or(|hz| !(0..=30).contains(&hz)) {
                return Err(refuse(&path, v.to_string(), "0-30"));
            }
        }
    }
    if p.sticks.as_ref().is_some_and(|s| s.extra_deadzone > 50) {
        return Err(refuse("sticks.extra_deadzone", "over 50", "0-50"));
    }
    if let Some(l) = &p.lights {
        let one = l.keyframes.len() == 1 && { let k = &l.keyframes[0]; [&k.led2, &k.led3, &k.led4].iter().all(|c| **c == k.led1) };
        if !one || !is_colour(&l.keyframes[0].led1) || !(1..=20).contains(&l.speed) {
            return Err(refuse("lights", "", "one steady colour like #ff8800"));
        }
    }
    if p.sticks.is_none() && p.triggers.is_none() && p.gyro.is_none() && p.paddles.is_none() {
        return Err(Error::Missing("settings".into()));
    }
    describe(&mut p.clone()) // also refuses values out of range
}

fn is_colour(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

// ------------------------------------------------------------ making one

/// Everything in a profile that can be shared, for the person to pick from.
#[derive(Serialize, Debug)]
pub struct Draft {
    pub preset: Preset,
    /// Parts left out, and why.
    pub blocked: Vec<(PartId, String)>,
}

/// Copy the named settings of `v` (dotted paths) into a new partial tree.
fn pick(v: &Value, at: &str, names: &[&str]) -> Table {
    let from = at.split('.').fold(v, |v, k| &v[k]);
    let inner: Table = names.iter().map(|n| (n.to_string(), from[*n].clone())).collect();
    at.rsplit('.').fold(inner, |t, k| Table::from_iter([(k.to_string(), Value::Table(t))]))
}

fn join(a: Table, b: Table) -> Table {
    let mut a = a;
    for (k, v) in b {
        match (a.get_mut(&k), v) {
            (Some(Value::Table(o)), Value::Table(n)) => *o = join(std::mem::take(o), n),
            (_, v) => drop(a.insert(k, v)),
        }
    }
    a
}

/// `need`: the deadzone each of this person's sticks needs. Only what they
/// added on top is shared, because every stick needs its own.
pub fn draft(profile: &Value, need: Deadzones) -> Result<Draft, Error> {
    let mut p: Profile = profile.clone().try_into().map_err(|e: toml::de::Error| Error::File(e.message().to_string()))?;
    // Factory settings have slightly bent points under "linear". Share the
    // straight line the app shows.
    for c in [&mut p.left_stick.shaping.curve, &mut p.right_stick.shaping.curve, &mut p.lt.curve, &mut p.rt.curve, &mut p.motion.aim.shaping.curve, &mut p.motion.tilt.shaping.curve] {
        if c.preset == "linear" {
            c.points = [[0, 0], [64, 64], [128, 128], [191, 191], [255, 255]];
        }
    }
    let profile = &Value::try_from(&p).map_err(|e| Error::File(e.to_string()))?;
    let mut blocked = Vec::new();

    let stick = ["trajectory", "anti_deadzone", "curve"];
    let mut sticks = join(pick(profile, "left_stick", &stick), pick(profile, "right_stick", &stick));
    for s in ["left_stick", "right_stick"] {
        sticks = join(sticks, pick(profile, &format!("{s}.deadzone"), &["max"]));
    }
    let extra = |dz: u8, need: u8| dz.saturating_sub(need) as u32;
    let extra = (extra(p.left_stick.shaping.deadzone.initial, need[0]) + extra(p.right_stick.shaping.deadzone.initial, need[1])).div_ceil(2);

    let trig = ["deadzone", "anti_deadzone", "hair_trigger", "curve"];
    let triggers = join(pick(profile, "lt", &trig), pick(profile, "rt", &trig));

    let mut gyro = Table::new();
    let MotionSet { aim, tilt } = &p.motion;
    for (n, m) in [("aim", aim), ("tilt", tilt)] {
        let mut names = vec!["activate"];
        if m.activate != "off" {
            names.extend(["activate_button", "x_axis", "output", "deadzone", "anti_deadzone", "curve", "xy_scale"]);
            match m.shaping.output.as_str() {
                "mouse" => names.push("mouse_dpi"),
                "direction_keys" => names.push("direction_keys"),
                _ => {}
            }
        }
        gyro = join(gyro, pick(profile, &format!("motion.{n}"), &names));
    }

    let mut paddles = Table::new();
    for n in ["l4", "r4"] {
        paddles = join(paddles, pick(profile, &format!("buttons.{n}"), &["map", "turbo", "turbo_hz", "continuous"]));
        paddles = join(paddles, pick(profile, &format!("macros.{n}"), &["enabled"]));
    }
    let keyboard = |b: &Button| b.map.iter().any(|k| !is_button(k));

    let part = |set: Table| Some(Part { text: String::new(), set });
    let mut out = Preset {
        id: String::new(), name: String::new(), about: String::new(), game: None, by: None,
        sticks: Some(Sticks { text: String::new(), extra_deadzone: extra as u8, set: sticks }),
        triggers: part(triggers), gyro: part(gyro), paddles: part(paddles),
        lights: Some(steady("#ff0000")),
    };
    if safe("gyro", &Value::Table(out.gyro.as_ref().unwrap().set.clone())).is_err() {
        out.gyro = None;
        blocked.push((PartId::Gyro, "Uses keyboard or mouse buttons, which can't be shared".into()));
    }
    if p.macros.l4.enabled || p.macros.r4.enabled {
        out.paddles = None;
        blocked.push((PartId::Paddles, "A paddle runs a macro, which can't be shared".into()));
    } else if keyboard(&p.buttons["l4"]) || keyboard(&p.buttons["r4"]) {
        out.paddles = None;
        blocked.push((PartId::Paddles, "A paddle isn't a plain controller button, so it can't be shared".into()));
    }
    describe(&mut out)?;
    Ok(Draft { preset: out, blocked })
}

pub fn steady(colour: &str) -> Look {
    let c = || colour.to_string();
    Look { text: LIGHTS_TEXT.into(), speed: 10, keyframes: vec![Keyframe { led1: c(), led2: c(), led3: c(), led4: c() }] }
}

/// The file to share. Refuses anything the check would refuse.
pub fn to_toml(p: &Preset) -> Result<String, Error> {
    let mut p = Preset { id: String::new(), ..p.clone() };
    check(&p)?;
    // The app writes these from the settings, so they can't say something else.
    for t in [p.sticks.as_mut().map(|s| &mut s.text), p.triggers.as_mut().map(|s| &mut s.text), p.gyro.as_mut().map(|s| &mut s.text), p.paddles.as_mut().map(|s| &mut s.text), p.lights.as_mut().map(|s| &mut s.text)].into_iter().flatten() {
        t.clear();
    }
    toml::to_string(&p).map_err(|e| Error::File(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preset;

    fn named(mut p: Preset) -> Preset {
        (p.name, p.about, p.game) = ("My setup".into(), "Quick turns".into(), Some("Helldivers 2".into()));
        p
    }
    fn mine(change: impl Fn(&mut Profile)) -> Value {
        let mut p: Profile = decode(REC, FIXTURE).unwrap().try_into().unwrap();
        change(&mut p);
        Value::try_from(p).unwrap()
    }

    /// Guards the folder: a file that fails here can't be released.
    #[test]
    fn every_shared_preset_passes_the_check() {
        let mut names: Vec<String> = COMMUNITY.iter().map(|(id, t)| from_shared(id, t).unwrap_or_else(|e| panic!("{id}: {e}")).name).collect();
        let n = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), n, "two shared presets have the same name");
    }

    #[test]
    fn a_shared_starter_comes_back_the_same() {
        let base = decode(REC, FIXTURE).unwrap();
        let all = [PartId::Sticks, PartId::Triggers, PartId::Gyro, PartId::Paddles];
        for s in preset::starters() {
            let have = s.over_profile(&base, &all, [8, 5]).unwrap();
            let d = draft(&have, [8, 5]).unwrap();
            assert!(d.blocked.is_empty(), "{}", s.id);
            let text = to_toml(&named(d.preset)).unwrap();
            let got = from_shared("x", &text).unwrap().over_profile(&base, &all, [8, 5]).unwrap();
            if s.id != "racing" { // its right stick keeps whatever deadzone it had
                assert_eq!(got, have, "{}", s.id);
            }
        }
    }

    #[test]
    fn says_what_it_does() {
        let v = preset::starters()[4].over_profile(&decode(REC, FIXTURE).unwrap(), &[PartId::Sticks, PartId::Triggers, PartId::Gyro, PartId::Paddles], [8, 8]).unwrap();
        let p = draft(&v, [8, 8]).unwrap().preset;
        assert_eq!(p.sticks.unwrap().text, "Both: gentle near the centre");
        assert_eq!(p.triggers.unwrap().text, "Both: adaptive hair trigger (10–90%), works from 5 to 95%, even all the way");
        assert_eq!(p.gyro.unwrap().text, "Aim moves the right stick while you hold LT");
        assert_eq!(p.paddles.unwrap().text, "L4 is A. R4 is B");
    }

    #[test]
    fn factory_linear_is_shared_as_a_straight_line() {
        let p = draft(&mine(|_| ()), [8, 8]).unwrap().preset;
        assert_eq!(p.sticks.unwrap().text, "Both: even all the way");
    }

    #[test]
    fn keyboard_keys_and_macros_cant_be_shared() {
        for k in ["key_enter", "mouse_left", "volume_up", "shift", "mic"] {
            let d = draft(&mine(|p| p.buttons.get_mut("l4").unwrap().map = vec!["a".into(), k.into()]), [8, 8]).unwrap();
            assert!(d.preset.paddles.is_none() && d.blocked.len() == 1, "{k}");
        }
        assert!(draft(&mine(|p| p.macros.r4.enabled = true), [8, 8]).unwrap().preset.paddles.is_none());
        let keys = mine(|p| {
            p.motion.aim.activate = "always".into();
            p.motion.aim.shaping.output = "direction_keys".into();
            p.motion.aim.shaping.direction_keys.up = "key_w".into();
        });
        assert!(draft(&keys, [8, 8]).unwrap().preset.gyro.is_none());
    }

    #[test]
    fn an_edited_file_is_refused() {
        let ok = to_toml(&named(draft(&mine(|_| ()), [8, 8]).unwrap().preset)).unwrap();
        assert!(from_shared("x", &ok).is_ok());
        for (from, to) in [
            ("map = [\"lb\"]", "map = [\"key_enter\"]"),
            ("map = [\"lb\"]", "map = [\"0x67\"]"),
            ("map = [\"lb\"]", "map = [\"KEY_ENTER\"]"),
            ("turbo_hz = 0", "turbo_hz = 99"),
            ("trajectory = \"circle\"", "invert_y = true"),
            ("enabled = false", "enabled = true"),
            ("enabled = false", "enabled = false\nactions = [{ key = \"key_a\", hold_ms = 1, gap_ms = 1 }]"),
            ("mode = \"off\"", "mode = \"0x55\""),
            ("name = \"My setup\"", "name = \"My\\nsetup\""),
            ("game = \"Helldivers 2\"\n", ""),
            ("#ff0000", "red"),
        ] {
            assert!(ok.contains(from), "{from}\n{ok}");
            assert!(from_shared("x", &ok.replacen(from, to, 1)).is_err(), "{from} -> {to}");
        }
        // A made-up description is replaced by the real one.
        let lie = ok.replacen("[paddles.set", "[paddles]\ntext = \"Harmless\"\n\n[paddles.set", 1);
        assert_eq!(from_shared("x", &lie).unwrap().paddles.unwrap().text, "L4 is LB. R4 is R4");
    }
}
