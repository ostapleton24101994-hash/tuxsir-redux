//! Loading a preset onto the controller, and making one to share.

use serde::Serialize;
use tauri::State;
use tuxsir_core::preset::{self, Deadzones, PartId, Preset};
use tuxsir_core::{share, Record};

use crate::{apply_to, err, from_json, read_only, record, save_before, with_session, AppState, Res};

#[tauri::command]
pub fn list_presets() -> Vec<Preset> {
    preset::starters().into_iter().chain(share::community()).collect()
}

/// What could be shared from this profile (nothing leaves the computer here).
#[tauri::command]
pub fn preset_draft(settings_json: serde_json::Value, need: Option<Deadzones>) -> Res<share::Draft> {
    share::draft(&from_json(settings_json)?, need.unwrap_or([preset::STANDARD_DEADZONE; 2])).map_err(err)
}

/// The finished text of a preset to share, after the same check it gets later.
#[tauri::command]
pub fn preset_text(preset: serde_json::Value) -> Res<String> {
    let p: Preset = serde_json::from_value(preset).map_err(err)?;
    share::to_toml(&p).map_err(err)
}

#[derive(Serialize)]
pub struct Loaded {
    /// The records it changed ("2", "lights"); empty when all matched already.
    changed: Vec<String>,
    /// Where the settings it replaced were saved.
    backup: Option<String>,
}

/// Put the chosen parts of a preset into profile `rec` (lights go into the
/// light slot that's showing). What it replaces is saved to one backup first.
/// `need`: the deadzone each stick needs, from the last health check.
#[tauri::command]
pub fn preset_load(state: State<AppState>, id: String, rec: String, parts: Vec<PartId>, need: Option<Deadzones>, allow_guessed: bool) -> Res<Loaded> {
    read_only()?;
    let p = list_presets().into_iter().find(|p| p.id == id).ok_or("no such preset")?;
    let r = record(&rec)?;
    if !matches!(r, Record::Profile(_)) {
        return Err("presets go into profiles 1-4".into());
    }
    let need = need.unwrap_or([preset::STANDARD_DEADZONE; 2]);
    with_session(&state, |s| {
        // Work everything out before writing anything.
        let mut todo = Vec::new();
        let mut plan = |r: Record, lights: bool| -> Res<()> {
            let have = s.pad.read(r).map_err(err)?;
            s.cache.insert(r, have.clone());
            let now = tuxsir_core::decode(r, &have).map_err(err)?;
            let want = if lights { p.over_lights(&now) } else { p.over_profile(&now, &parts, need) }.map_err(err)?;
            if tuxsir_core::encode(r, &have, &want).map_err(err)? != have {
                todo.push((r, have, want));
            }
            Ok(())
        };
        if parts.iter().any(|p| *p != PartId::Lights) {
            plan(r, false)?;
        }
        if parts.contains(&PartId::Lights) {
            plan(Record::Lights, true)?;
        }
        if todo.is_empty() {
            return Ok(Loaded { changed: vec![], backup: None });
        }
        let old: Vec<_> = todo.iter().map(|(r, have, _)| (*r, have.clone())).collect();
        let what = if old[0].0 == Record::Lights { "load-lights".to_string() } else { format!("load-{}", r.name()) };
        let backup = save_before(s, &what, &old)?.display().to_string();
        let mut changed = Vec::new();
        for (r, _, want) in &todo {
            apply_to(s, *r, want, allow_guessed)?;
            changed.push(if *r == Record::Lights { "lights".into() } else { rec.clone() });
        }
        Ok(Loaded { changed, backup: Some(backup) })
    })
}
