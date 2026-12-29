use super::*;
use MessageArg::{Number, Text};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

fn signature(catalog: &Value) -> Result<BTreeMap<&str, BTreeSet<&str>>, String> {
    let mut keys = BTreeMap::new();
    for (key, message) in catalog.as_object().unwrap() {
        for (index, _) in key.match_indices('.') {
            let prefix = &key[..index];
            if catalog.get(prefix).is_some() {
                return Err(format!("{prefix} is also a prefix of {key}"));
            }
        }
        let forms = if let Some(forms) = message.as_object() {
            if !forms.contains_key("other") {
                return Err(format!("{key} lacks other"));
            }
            forms
                .iter()
                .map(|(category, form)| (category.as_str(), form))
                .collect::<Vec<_>>()
        } else {
            vec![("other", message)]
        };
        let mut slots = BTreeSet::new();
        let mut by_form = Vec::new();
        for (category, form) in forms {
            if !matches!(category, "zero" | "one" | "two" | "few" | "many" | "other") {
                return Err(format!("{key} has unknown plural category {category}"));
            }
            let mut names = BTreeSet::new();
            let text = form
                .as_str()
                .ok_or_else(|| format!("{key} needs a string"))?;
            for tail in text.split('{').skip(1) {
                let (name, _) = tail
                    .split_once('}')
                    .ok_or_else(|| format!("unclosed slot in {key}"))?;
                names.insert(name);
            }
            slots.extend(names.iter().copied());
            by_form.push((category, names));
        }
        for (category, names) in by_form {
            for &slot in slots.difference(&names) {
                if category == "other" || slot != "count" {
                    return Err(format!("{key}.{category} lacks {{{slot}}}"));
                }
            }
        }
        keys.insert(key.as_str(), slots);
    }
    Ok(keys)
}

fn check_catalog(reference: &Value, catalog: &Value) -> Result<(), String> {
    let expected = signature(reference)?;
    let actual = signature(catalog)?;
    for key in expected.keys().chain(actual.keys()) {
        if expected.get(key) != actual.get(key) {
            return Err(format!("key or placeholders differ for {key}"));
        }
    }
    Ok(())
}

#[test]
fn catalogs_have_matching_keys_and_placeholders() {
    let messages = Messages::load();
    let english = messages.catalog("en").unwrap();
    for catalog in &messages.catalogs {
        check_catalog(&english.messages, &catalog.messages)
            .unwrap_or_else(|error| panic!("{}: {error}", catalog.tag));
    }
}

#[test]
fn requires_all_slots_in_other_and_all_but_count_in_remaining_forms() {
    let reference = json!({"key":{"one":"{actor}","other":"{actor} {count}"}});
    check_catalog(&reference, &json!({"key":"{actor} {count}"})).unwrap();
    for broken in [
        json!({"different":"{actor} {count}"}),
        json!({"key":{"one":"{actor} {count}"}}),
        json!({"key":{"one":"{actor} {count}","other":"{actor}"}}),
        json!({"key":{"one":"{actor}","other":"{count}"}}),
        json!({"key":{"one":"{count}","other":"{actor} {count}"}}),
        json!({"key":{"oen":"{actor}","other":"{actor} {count}"}}),
        json!({"key":"{count}"}),
    ] {
        assert!(check_catalog(&reference, &broken).is_err());
    }
}

#[test]
fn rejects_a_key_that_is_also_a_prefix_of_another_key() {
    let catalog = json!({"time.test":"a","time.test.more.detail":"b"});
    assert!(check_catalog(&catalog, &catalog).is_err());
}

#[test]
fn embedded_catalogs_match_index_and_disk() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../locales");
    let index: Vec<Value> =
        serde_json::from_slice(&fs::read(dir.join("index.json")).unwrap()).unwrap();
    let tags: Vec<_> = index
        .iter()
        .map(|entry| entry["tag"].as_str().unwrap())
        .collect();
    assert!(tags.is_sorted(), "locales/index.json must be in tag order");
    assert_eq!(Messages::load().shipped().tags(), tags);
    let mut files: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension().is_some_and(|ext| ext == "json") && !path.ends_with("index.json")
        })
        .collect();
    files.sort_by_key(|path| path.file_stem().unwrap().to_owned());
    assert_eq!(files.len(), EMBEDDED.len());
    for (path, &(tag, source)) in files.iter().zip(EMBEDDED) {
        assert_eq!(path, &dir.join(format!("{tag}.json")));
        assert_eq!(fs::read_to_string(path).unwrap(), source);
    }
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
