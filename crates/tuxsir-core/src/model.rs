//! What differs from one controller model to another, in one place.
//!
//! Only the Cyclone 2 is supported and tested. To add another GameSir pad,
//! first show with captures that it speaks the same protocol (PROTOCOL.md),
//! then add it to `MODELS`, and its USB IDs to
//! packaging/linux/70-tuxsir-redux.rules. The settings layout in profile.rs
//! and lights.rs is the Cyclone 2's; a pad that differs there needs its own.

#[derive(Debug, PartialEq, Eq)]
pub struct Model {
    /// Short name, as shown in the app.
    pub name: &'static str,
    /// Colours it's sold in, offered when naming a new controller.
    pub colours: &'static [&'static str],
    pub vid: u16,
    /// On the cable, in XInput mode. The config channel only exists there.
    pub pid_wired: u16,
    /// The 2.4 GHz dongle while the pad is connected to it in XInput mode.
    /// Same config channel, messages passed straight through.
    pub pid_dongle: u16,
    /// Pad firmware versions tried with real writes.
    pub tested_firmware: &'static [&'static str],
}

pub static MODELS: &[Model] = &[Model {
    name: "Cyclone 2",
    colours: &["Black", "White"],
    vid: 0x3537,
    pid_wired: 0x1053,
    pid_dongle: 0x100b, // 3537:0575 when idle
    tested_firmware: &["3.2.6", "3.5.6"],
}];

impl Model {
    pub fn tested(&self, firmware: &str) -> bool {
        self.tested_firmware.contains(&firmware)
    }
}
