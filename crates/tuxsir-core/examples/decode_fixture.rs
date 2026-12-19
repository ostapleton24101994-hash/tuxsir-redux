//! Print the capture-000 fixtures as TOML (used to make UI sample data).
fn main() {
    let p = include_bytes!("../tests/fixtures/profile2_capture000.bin");
    let l = include_bytes!("../tests/fixtures/lights_capture000.bin");
    let mut t = toml::Table::new();
    t.insert("profile".into(), tuxsir_core::decode(tuxsir_core::Record::Profile(2), p).unwrap());
    t.insert("lights".into(), tuxsir_core::decode(tuxsir_core::Record::Lights, l).unwrap());
    print!("{}", toml::to_string(&t).unwrap());
}
