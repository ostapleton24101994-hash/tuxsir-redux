//! Settings as dotted paths (`left_stick.deadzone.initial`), and which of
//! them are confirmed well enough to be written.

use std::collections::BTreeMap;

use toml::Value;

use crate::Error;

/// Settings confirmed by capture or by write (see PROTOCOL.md). `*` matches
/// one path segment, a trailing `**` matches anything below. Everything else
/// is "guessed" and needs `--allow-guessed` to change.
const CONFIRMED: &[&str] = &[
    // profile
    "report_rate",
    "vibration.left",
    "left_stick.**",
    // "confirmed by mirror": block position proven by a capture, field proven on its twin
    "right_stick.**",
    "lt.deadzone.initial",
    "lt.hair_trigger.mode",
    "lt.hair_trigger.initial",
    "rt.deadzone.initial",
    "rt.hair_trigger.mode",
    "rt.hair_trigger.initial",
    "buttons.*.turbo",
    "buttons.*.turbo_hz",
    "buttons.*.map",
    "buttons.*.continuous",
    "macros.l4.**",
    "macros.r4.**",
    "motion.*.activate",
    "motion.*.activate_button",
    "motion.*.x_axis",
    "motion.*.output",
    // lights
    "active_slot",
    "audio_reactive",
    "pick_up_to_wake",
    "sleep_minutes",
    "slots.*.speed",
    "slots.*.brightness",
    "slots.*.keyframes.*.*",
];

fn matches(pattern: &str, path: &str) -> bool {
    let p: Vec<&str> = pattern.split('.').collect();
    let s: Vec<&str> = path.split('.').collect();
    for (i, seg) in p.iter().enumerate() {
        if *seg == "**" {
            return true;
        }
        match s.get(i) {
            Some(x) if *seg == "*" || seg == x => {}
            _ => return false,
        }
    }
    p.len() == s.len()
}

/// Is this setting confirmed? Paths are relative to the record (no `lights.` prefix).
pub fn is_confirmed(path: &str) -> bool {
    CONFIRMED.iter().any(|p| matches(p, path))
}

/// Flatten a settings tree into `path -> value`. Tables and arrays of tables
/// are walked (arrays numbered from 1); other values are leaves.
pub fn flatten(v: &Value) -> BTreeMap<String, Value> {
    fn walk(prefix: &str, v: &Value, out: &mut BTreeMap<String, Value>) {
        let join = |k: &str| if prefix.is_empty() { k.to_string() } else { format!("{prefix}.{k}") };
        match v {
            Value::Table(t) => {
                for (k, x) in t {
                    walk(&join(k), x, out);
                }
            }
            Value::Array(a) if !a.is_empty() && a.iter().all(|x| x.is_table()) => {
                for (i, x) in a.iter().enumerate() {
                    walk(&join(&(i + 1).to_string()), x, out);
                }
            }
            _ => {
                out.insert(prefix.to_string(), v.clone());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk("", v, &mut out);
    out
}

/// One changed setting.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub path: String,
    pub old: Option<Value>,
    pub new: Option<Value>,
    pub confirmed: bool,
}

/// What differs between two settings trees.
pub fn changes(old: &Value, new: &Value) -> Vec<Change> {
    let (a, b) = (flatten(old), flatten(new));
    let mut keys: Vec<&String> = a.keys().chain(b.keys()).collect();
    keys.sort();
    keys.dedup();
    keys.into_iter()
        .filter(|k| a.get(*k) != b.get(*k))
        .map(|k| {
            // Removing keyframes only lowers the (confirmed) count byte, so a
            // vanished keyframe is fine.
            let confirmed = is_confirmed(k) || (k.contains(".keyframes.") && !b.contains_key(k));
            Change { path: k.clone(), old: a.get(k).cloned(), new: b.get(k).cloned(), confirmed }
        })
        .collect()
}

fn walk_mut<'a>(root: &'a mut Value, path: &str) -> Result<&'a mut Value, Error> {
    let mut cur = root;
    for seg in path.split('.') {
        cur = match cur {
            Value::Table(t) => t.get_mut(seg),
            Value::Array(a) => seg.parse::<usize>().ok().and_then(|i| i.checked_sub(1)).and_then(|i| a.get_mut(i)),
            _ => None,
        }
        .ok_or_else(|| Error::UnknownSetting(path.into()))?;
    }
    Ok(cur)
}

/// Look up one setting (or a whole section).
pub fn get(root: &Value, path: &str) -> Result<Value, Error> {
    let mut r = root.clone();
    walk_mut(&mut r, path).map(|v| v.clone())
}

/// Parse a command-line value: a TOML literal (`15`, `true`, `["a","b"]`),
/// or else a plain string (`mouse`, `#ff0000`).
pub fn parse_value(s: &str) -> Value {
    toml::from_str::<toml::Table>(&format!("v = {s}"))
        .ok()
        .and_then(|mut t| t.remove("v"))
        .unwrap_or_else(|| Value::String(s.to_string()))
}

/// Replace one setting. The new value must have the same type as the old one
/// (a number for a number, a list for a list...).
pub fn set(root: &mut Value, path: &str, value: Value) -> Result<(), Error> {
    let slot = walk_mut(root, path)?;
    if slot.is_table() {
        return Err(Error::Invalid { field: path.into(), value: value.to_string(), expected: "a single setting, not a whole section".into() });
    }
    // Allow a single name where a list of names is expected: `map a` -> ["a"].
    let value = match (&*slot, value) {
        (Value::Array(_), Value::String(s)) if s.is_empty() || s == "none" => Value::Array(vec![]),
        (Value::Array(_), Value::String(s)) => Value::Array(vec![Value::String(s)]),
        (_, v) => v,
    };
    if std::mem::discriminant(slot) != std::mem::discriminant(&value) {
        return Err(Error::Invalid { field: path.into(), value: value.to_string(), expected: format!("a value like {slot}") });
    }
    *slot = value;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns() {
        assert!(is_confirmed("left_stick.curve.points"));
        assert!(is_confirmed("buttons.a.map"));
        assert!(is_confirmed("right_stick.deadzone.max"));
        assert!(!is_confirmed("rt.deadzone.max"));
        assert!(is_confirmed("motion.tilt.activate"));
        assert!(is_confirmed("motion.tilt.output"));
        assert!(!is_confirmed("motion.tilt.invert_x"));
        assert!(is_confirmed("slots.2.keyframes.1.led3"));
        assert!(is_confirmed("slots.2.keyframes.5.led3"));
        assert!(!is_confirmed("slots.2.unknown"));
    }

    #[test]
    fn values() {
        assert_eq!(parse_value("15"), Value::Integer(15));
        assert_eq!(parse_value("mouse"), Value::String("mouse".into()));
        assert_eq!(parse_value("#ff0000"), Value::String("#ff0000".into()));
        assert_eq!(parse_value("true"), Value::Boolean(true));
    }

    #[test]
    fn set_and_diff() {
        let mut v: Value = toml::from_str("[a]\nx = 1\nmap = []\n").unwrap();
        let old = v.clone();
        set(&mut v, "a.x", Value::Integer(2)).unwrap();
        set(&mut v, "a.map", Value::String("lb".into())).unwrap();
        assert!(set(&mut v, "a.x", Value::String("no".into())).is_err());
        assert!(set(&mut v, "a.nope", Value::Integer(1)).is_err());
        let c = changes(&old, &v);
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].path, "a.map");
    }
}
