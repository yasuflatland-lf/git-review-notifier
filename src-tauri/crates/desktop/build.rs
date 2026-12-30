use std::{env, fs, path::PathBuf};

fn main() {
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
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
