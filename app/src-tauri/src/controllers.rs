//! The controllers this PC has met: a name and colour for each, kept in
//! ~/Documents/TuxSir/controllers.json. Pads are told apart by a hashed code
//! (`Hidraw::identity`), never by the serial number itself.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{data_dir, err, Res};

const NAME_MAX: usize = 32;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Controller {
    /// What to call it, always filled in.
    pub name: String,
    /// The name was typed in, rather than made from the model and colour.
    pub custom: bool,
    /// One of the model's colours, or "" when not chosen.
    pub colour: String,
    /// The welcome window has been answered or dismissed.
    pub asked: bool,
}

pub type Controllers = BTreeMap<String, Controller>;

fn path() -> PathBuf {
    data_dir().join("controllers.json")
}

pub fn load() -> Controllers {
    let Ok(text) = fs::read_to_string(path()) else { return Controllers::new() };
    serde_json::from_str(&text).unwrap_or_else(|_| {
        // Unreadable (edited by hand?): keep it aside instead of overwriting it.
        let _ = fs::rename(path(), data_dir().join("controllers.json.bad"));
        Controllers::new()
    })
}

fn save(all: &Controllers) -> Res<()> {
    fs::create_dir_all(data_dir()).map_err(err)?;
    fs::write(path(), serde_json::to_string_pretty(all).map_err(err)?).map_err(err)
}

/// Has this pad had its first backup? 0.3.2 kept a plain list of codes.
pub fn known(id: &str) -> bool {
    load().contains_key(id) || fs::read_to_string(data_dir().join(".known-controllers")).is_ok_and(|t| t.lines().any(|l| l == id))
}

/// "Cyclone 2", "Cyclone 2 (1)"... or, with a colour, "Cyclone 2 (Black)",
/// "Cyclone 2 (Black 2)"...: the first one no other pad has.
fn auto_name(all: &Controllers, id: &str, model: &str, colour: &str) -> String {
    let free = |n: &String| !all.iter().any(|(k, c)| k != id && c.name == *n);
    let first = if colour.is_empty() { model.to_string() } else { format!("{model} ({colour})") };
    let more = (1..).map(|n| if colour.is_empty() { format!("{model} ({n})") } else { format!("{model} ({colour} {})", n + 1) });
    std::iter::once(first).chain(more).find(free).expect("endless")
}

/// Set a pad's colour and name; an empty name means one is made for it.
fn rename(all: &mut Controllers, id: &str, model: &str, colour: &str, typed: &str, asked: bool) -> Controller {
    let typed: String = typed.trim().chars().take(NAME_MAX).collect();
    let custom = !typed.trim().is_empty();
    let name = if custom { typed.trim().to_string() } else { auto_name(all, id, model, colour) };
    let c = Controller { name, custom, colour: colour.into(), asked };
    all.insert(id.into(), c.clone());
    c
}

/// The pad's entry, made (with a default name) the first time it's seen.
pub fn get_or_add(id: &str, model: &str) -> Res<Controller> {
    let mut all = load();
    if let Some(c) = all.get(id) {
        return Ok(c.clone());
    }
    let c = rename(&mut all, id, model, "", "", false);
    save(&all)?;
    Ok(c)
}

pub fn set(id: &str, model: &str, colour: &str, typed: &str) -> Res<Controller> {
    let mut all = load();
    let c = rename(&mut all, id, model, colour, typed, true);
    save(&all)?;
    Ok(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    const M: &str = "Cyclone 2";

    #[test]
    fn default_names_count_up() {
        let mut all = Controllers::new();
        assert_eq!(rename(&mut all, "a", M, "", "", false).name, "Cyclone 2");
        assert_eq!(rename(&mut all, "b", M, "", "", false).name, "Cyclone 2 (1)");
        assert_eq!(rename(&mut all, "c", M, "", "", false).name, "Cyclone 2 (2)");
        // Skipping keeps the name it already had.
        assert_eq!(rename(&mut all, "b", M, "", "", true).name, "Cyclone 2 (1)");
    }

    #[test]
    fn colours_and_own_names() {
        let mut all = Controllers::new();
        assert_eq!(rename(&mut all, "a", M, "Black", "", true).name, "Cyclone 2 (Black)");
        assert_eq!(rename(&mut all, "b", M, "Black", "", true).name, "Cyclone 2 (Black 2)");
        assert_eq!(rename(&mut all, "c", M, "White", "", true).name, "Cyclone 2 (White)");
        let own = rename(&mut all, "a", M, "Black", "  Living room ", true);
        assert_eq!((own.name.as_str(), own.custom, own.colour.as_str()), ("Living room", true, "Black"));
        // Clearing the name goes back to a made one.
        assert_eq!(rename(&mut all, "a", M, "Black", "", true).name, "Cyclone 2 (Black)");
        assert_eq!(rename(&mut all, "a", M, "", &"x".repeat(80), true).name.len(), NAME_MAX);
    }
}
