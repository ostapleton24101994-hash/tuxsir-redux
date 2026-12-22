//! Lists the shared presets in `presets/community/`, so they're built in.
use std::{env, fs, path::Path};

fn main() {
    let dir = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../presets/community");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files: Vec<_> = fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "toml")).collect();
    files.sort();
    let list: String = files
        .iter()
        .map(|p| format!("({:?}, include_str!({:?})),", p.file_stem().unwrap().to_string_lossy(), p.canonicalize().unwrap()))
        .collect();
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("community.rs"), format!("&[{list}]")).unwrap();
}
