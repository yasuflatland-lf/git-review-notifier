use super::*;
use MessageArg::{Number, Text};
use serde_json::json;
use std::{fs, path::Path};

#[test]
fn index_lists_every_catalog_in_tag_order() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../locales");
    let index: Vec<Value> =
        serde_json::from_slice(&fs::read(dir.join("index.json")).unwrap()).unwrap();
    let tags: Vec<_> = index
        .iter()
        .map(|entry| entry["tag"].as_str().unwrap())
        .collect();
    assert!(tags.is_sorted(), "locales/index.json must be in tag order");
    let mut files: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension().is_some_and(|ext| ext == "json") && !path.ends_with("index.json")
        })
        .map(|path| path.file_stem().unwrap().to_str().unwrap().to_owned())
        .collect();
    files.sort();
    assert_eq!(files, tags);
}

#[test]
fn selects_plural_forms_and_substitutes_once() {
    let messages = Messages::load();
    let en = Locale::new("en", &messages.shipped()).unwrap();
    let ja = Locale::new("ja", &messages.shipped()).unwrap();
    let japanese = messages.catalog("ja").unwrap();
    let tooltip = "tray.tooltip";
    assert_eq!(
        messages.text(&ja, tooltip, &[("count", Number(1))]),
        japanese.messages[tooltip]["other"]
            .as_str()
            .unwrap()
            .replace("{count}", "1")
    );
    assert_eq!(
        messages.text(&en, tooltip, &[("count", Number(1))]),
        "1 needs you"
    );
    assert_eq!(
        messages.text(&en, tooltip, &[("count", Number(2))]),
        "2 need you"
    );
    assert_eq!(
        messages.text(&en, tooltip, &[("count", Text("1"))]),
        "1 need you"
    );
    assert_eq!(messages.text(&en, tooltip, &[]), "{count} need you");
    assert_eq!(
        messages.text(
            &en,
            "notification.comments",
            &[("title", Text("{count}")), ("count", Number(1))]
        ),
        "{count} · 1 comment"
    );
    assert_eq!(
        messages.text(&en, "settings.grouping.hint", &[]),
        "Text up to {id} is the group name. {n} sets the order."
    );
}

#[test]
fn missing_translations_use_english_rules_then_the_key() {
    let mut messages = Messages::load();
    let ja = Locale::new("ja", &messages.shipped()).unwrap();
    messages
        .catalogs
        .iter_mut()
        .find(|c| c.tag == "ja")
        .unwrap()
        .messages = json!({});
    assert_eq!(
        messages.text(&ja, "tray.tooltip", &[("count", Number(1))]),
        "1 needs you"
    );
    assert_eq!(messages.text(&ja, "panel.missing", &[]), "panel.missing");
}

#[test]
fn uses_base_language_rules_then_other_for_unsupported_locales() {
    let forms = r#"{"key":{"one":"single","other":"default"}}"#;
    assert_eq!(
        Catalog::load("en-GB", forms).template("key", Some(1)),
        Some("single")
    );
    assert_eq!(
        Catalog::load("qaa", forms).template("key", Some(1)),
        Some("default")
    );
}
