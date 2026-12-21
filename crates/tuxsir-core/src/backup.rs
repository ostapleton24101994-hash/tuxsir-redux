//! Full backups: every record, byte for byte, in a small TOML file.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::protocol::Record;
use crate::Error;

pub const FORMAT: u32 = 1;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Backup {
    pub tuxsir_backup: u32,
    pub created: String,
    pub firmware: String,
    /// Which pad it came from (`Hidraw::identity`, a hashed code), and what it
    /// was called then. Missing in backups made before 0.3.3.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controller: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controller_name: Option<String>,
    /// Record name (profile1..4, shift, lights) -> hex bytes.
    pub records: BTreeMap<String, String>,
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

impl Backup {
    pub fn new(created: String, firmware: String, records: &[(Record, Vec<u8>)]) -> Backup {
        Backup {
            tuxsir_backup: FORMAT,
            created,
            firmware,
            controller: None,
            controller_name: None,
            records: records.iter().map(|(r, b)| (r.name(), hex(b))).collect(),
        }
    }

    /// Say which pad this backup is from.
    pub fn from_pad(mut self, id: String, name: Option<String>) -> Backup {
        self.controller = Some(id);
        self.controller_name = name;
        self
    }

    pub fn to_toml(&self) -> String {
        format!(
            "# TuxSir Redux full controller backup. Restore with: tuxsir restore FILE\n{}",
            toml::to_string(self).expect("backup serialises")
        )
    }

    pub fn from_toml(s: &str) -> Result<Backup, Error> {
        let b: Backup = toml::from_str(s).map_err(|e| Error::File(e.to_string()))?;
        if b.tuxsir_backup != FORMAT {
            return Err(Error::File(format!("unsupported backup format {}", b.tuxsir_backup)));
        }
        Ok(b)
    }

    /// The records in this backup, checked for the right length.
    pub fn records(&self) -> Result<Vec<(Record, Vec<u8>)>, Error> {
        let mut out = Vec::new();
        for rec in Record::all() {
            if let Some(h) = self.records.get(&rec.name()) {
                let b = unhex(h).ok_or_else(|| Error::File(format!("{}: not valid hex", rec.name())))?;
                if b.len() != rec.len() {
                    return Err(Error::Length { expected: rec.len(), got: b.len() });
                }
                out.push((rec, b));
            }
        }
        if let Some(k) = self.records.keys().find(|k| Record::parse(k).is_none()) {
            return Err(Error::File(format!("unknown record {k}")));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let p2 = include_bytes!("../tests/fixtures/profile2_capture000.bin").to_vec();
        let l = include_bytes!("../tests/fixtures/lights_capture000.bin").to_vec();
        let b = Backup::new("now".into(), "3.2.6".into(), &[(Record::Profile(2), p2.clone()), (Record::Lights, l.clone())]);
        assert!(!b.to_toml().contains("controller ="));
        let named = b.clone().from_pad("pad-1".into(), Some("Cyclone 2 (Black)".into()));
        assert_eq!(Backup::from_toml(&named.to_toml()).unwrap(), named);
        let back = Backup::from_toml(&b.to_toml()).unwrap();
        assert_eq!(back.records().unwrap(), vec![(Record::Profile(2), p2), (Record::Lights, l)]);
    }
}
