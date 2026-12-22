//! TuxSir Redux core: read and write GameSir Cyclone 2 settings on Linux.
//!
//! Unofficial. The protocol was worked out by watching USB traffic between
//! GameSir Connect and the controller; see PROTOCOL.md. Nothing here touches
//! firmware.

pub mod backup;
pub mod battery;
pub mod calibrate;
pub mod device;
pub mod health;
pub mod keys;
pub mod lights;
pub mod model;
pub mod preset;
pub mod profile;
pub mod protocol;
pub mod settings;
pub mod share;

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use toml::Value;

pub use lights::Lights;
pub use profile::Profile;
pub use protocol::Record;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("controller not found. Connect it by cable or the 2.4 GHz dongle, make sure it's in XInput mode (green light; hold View + Menu to cycle modes), and that no virtual machine has it.")]
    NotFound,
    #[error("no permission to open {0}. Install the udev rule (see README) or log out and back in.")]
    Permission(PathBuf),
    #[error("the controller didn't answer {0} (tried 5 times)")]
    Timeout(String),
    #[error("the controller refused {0}")]
    Refused(String),
    #[error("unexpected answer from the controller")]
    BadAnswer,
    #[error("{field}: '{value}' isn't valid (expected {expected})")]
    Invalid { field: String, value: String, expected: String },
    #[error("{0}: missing")]
    Missing(String),
    #[error("no setting called '{0}'")]
    UnknownSetting(String),
    #[error("record has {got} bytes, expected {expected}")]
    Length { expected: usize, got: usize },
    #[error("file: {0}")]
    File(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// A record's settings as a TOML tree.
pub fn decode(rec: Record, bytes: &[u8]) -> Result<Value, Error> {
    let v = match rec {
        Record::Lights => Value::try_from(Lights::decode(bytes)?),
        _ => Value::try_from(Profile::decode(bytes)?),
    };
    v.map_err(|e| Error::File(e.to_string()))
}

/// Put a settings tree into a copy of the record's current bytes.
pub fn encode(rec: Record, base: &[u8], v: &Value) -> Result<Vec<u8>, Error> {
    let bad = |e: toml::de::Error| Error::File(e.message().to_string());
    match rec {
        Record::Lights => v.clone().try_into::<Lights>().map_err(bad)?.encode(base),
        _ => v.clone().try_into::<Profile>().map_err(bad)?.encode(base),
    }
}

pub const FILE_FORMAT: u32 = 1;

/// Header of an exported settings file (the config library).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct FileInfo {
    pub format: u32,
    /// "profile" or "lights".
    pub kind: String,
    pub firmware: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct SettingsFile {
    pub tuxsir: FileInfo,
    pub settings: Value,
}

impl SettingsFile {
    pub fn kind_of(rec: Record) -> &'static str {
        match rec {
            Record::Lights => "lights",
            _ => "profile",
        }
    }

    pub fn to_toml(&self) -> String {
        let note = if self.tuxsir.kind == "lights" {
            "# TuxSir Redux lights. Load with: tuxsir import FILE lights\n"
        } else {
            "# TuxSir Redux profile. Load with: tuxsir import FILE <1-4|shift>\n"
        };
        format!("{note}{}", toml::to_string(self).expect("settings serialise"))
    }

    pub fn from_toml(s: &str) -> Result<SettingsFile, Error> {
        let f: SettingsFile = toml::from_str(s).map_err(|e| Error::File(e.to_string()))?;
        if f.tuxsir.format != FILE_FORMAT {
            return Err(Error::File(format!("unsupported file format {}", f.tuxsir.format)));
        }
        Ok(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_round_trip_is_byte_exact() {
        for (rec, b) in [
            (Record::Profile(2), &include_bytes!("../tests/fixtures/profile2_capture000.bin")[..]),
            (Record::Lights, &include_bytes!("../tests/fixtures/lights_capture000.bin")[..]),
        ] {
            let v = decode(rec, b).unwrap();
            let file = SettingsFile { tuxsir: FileInfo { format: 1, kind: SettingsFile::kind_of(rec).into(), firmware: "3.2.6".into() }, settings: v };
            let back = SettingsFile::from_toml(&file.to_toml()).unwrap();
            assert_eq!(encode(rec, b, &back.settings).unwrap(), b);
        }
    }
}
