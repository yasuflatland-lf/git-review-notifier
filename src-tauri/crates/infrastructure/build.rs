use std::{env, fs, path::PathBuf};

fn main() {
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../locales");
    let index = directory.join("index.json");
    println!("cargo:rerun-if-changed={}", index.display());
    let languages: Vec<serde_json::Value> =
        serde_json::from_slice(&fs::read(index).unwrap()).unwrap();
    let mut table = String::from("&[\n");
    for language in languages {
        let tag = language["tag"].as_str().expect("language tag");
        let path = directory.join(format!("{tag}.json"));
        println!("cargo:rerun-if-changed={}", path.display());
        table.push_str(&format!("({tag:?}, include_str!({path:?})),\n"));
    }
    table.push(']');
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(output.join("catalogs.rs"), table).unwrap();

    let icons = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../icons/tray");
    let mut table = String::from("&[\n");
    for name in (0..100).map(|n| n.to_string()).chain(["99+".into()]) {
        let plain = icons.join(format!("{name}.png"));
        let dot = icons.join(format!("{name}-dot.png"));
        table.push_str(&format!(
            "[include_bytes!({plain:?}), include_bytes!({dot:?})],\n"
        ));
    }
    table.push(']');
    fs::write(output.join("icons.rs"), table).unwrap();

    let bell = icons.join("template.png");
    let mut macos = format!("&[include_bytes!({bell:?}),\n");
    for count in (1..100).map(|n| n.to_string()).chain(["99+".into()]) {
        let badge = icons.join(format!("macos-badge-{count}.png"));
        macos.push_str(&format!("include_bytes!({badge:?}),\n"));
    }
    macos.push(']');
    fs::write(output.join("macos.rs"), macos).unwrap();
}
