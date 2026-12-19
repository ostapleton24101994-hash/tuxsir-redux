//! Phase 7 feasibility test: KDE tray icon with rich hover hints.
use ksni::blocking::TrayMethods;
use std::path::PathBuf;

struct Tray {
    icons: PathBuf,
}

const HINTS: &str = "<b>Modes</b><br/>\
Menu + Share: cycle XInput (green) → Switch (red) → PS4 (blue)<br/>\
Hold M: show the current mode colour<br/><br/>\
<b>Profiles</b><br/>\
M + right stick up / down: switch profile 1–4<br/><br/>\
<b>Lights</b><br/>\
M + left stick left / right: switch animation slot I–IV<br/><br/>\
<b>Pairing</b> <i>(from the manual, not yet tried)</i><br/>\
Home + A: pair in Android mode<br/><br/>\
<b>Stuck?</b> Paperclip in the reset hole on the back.";

impl ksni::Tray for Tray {
    fn id(&self) -> String {
        "tuxsir-redux-tray-test".into()
    }
    fn title(&self) -> String {
        "TuxSir Redux".into()
    }
    fn icon_theme_path(&self) -> String {
        self.icons.to_string_lossy().into_owned()
    }
    fn icon_name(&self) -> String {
        "tuxsir-redux-symbolic".into()
    }
    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            icon_name: "tuxsir-redux-symbolic".into(),
            icon_pixmap: vec![],
            title: "TuxSir Redux: Cyclone 2 connected (wired)".into(),
            description: HINTS.into(),
        }
    }
    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::*;
        vec![
            StandardItem { label: "Open TuxSir Redux".into(), activate: Box::new(|_| println!("open clicked")), ..Default::default() }.into(),
            StandardItem { label: "Show shortcut hints".into(), activate: Box::new(|_| println!("hints clicked")), ..Default::default() }.into(),
            MenuItem::Separator,
            StandardItem { label: "Quit".into(), activate: Box::new(|_| std::process::exit(0)), ..Default::default() }.into(),
        ]
    }
    fn activate(&mut self, _x: i32, _y: i32) {
        println!("left-clicked");
    }
}

fn main() {
    let icons = std::env::current_dir().unwrap().join("icons");
    let _handle = Tray { icons }.spawn().expect("tray failed to start (is a StatusNotifier host running?)");
    println!("tray test running; hover the icon. Ctrl+C or Quit to stop.");
    loop {
        std::thread::park();
    }
}
