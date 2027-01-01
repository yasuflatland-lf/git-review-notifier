//! Shared messages for the tray and notifications.
use intl_pluralrules::{PluralCategory, PluralRuleType, PluralRules};
use pr_nudger_domain::language::{Locale, ShippedLocales};
use serde_json::Value;
use unic_langid::LanguageIdentifier;

const EMBEDDED: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/catalogs.rs"));

pub enum MessageArg<'a> {
    Text(&'a str),
    Number(u64),
}

struct Catalog {
    tag: &'static str,
    messages: Value,
    rules: Option<PluralRules>,
}

impl Catalog {
    fn load(tag: &'static str, json: &str) -> Self {
        let locale: LanguageIdentifier = tag.parse().expect("valid language tag");
        let rules = PluralRules::create(locale.clone(), PluralRuleType::CARDINAL)
            .or_else(|_| {
                PluralRules::create(
                    LanguageIdentifier::from_parts(locale.language, None, None, &[]),
                    PluralRuleType::CARDINAL,
                )
            })
            .ok();
        Self {
            tag,
            messages: serde_json::from_str(json).unwrap(),
            rules,
        }
    }

    fn template(&self, key: &str, count: Option<u64>) -> Option<&str> {
        let message = self.messages.get(key)?;
        if let Some(text) = message.as_str() {
            return Some(text);
        }
        let category = match count.and_then(|n| self.rules.as_ref()?.select(n).ok()) {
            Some(PluralCategory::ZERO) => "zero",
            Some(PluralCategory::ONE) => "one",
            Some(PluralCategory::TWO) => "two",
            Some(PluralCategory::FEW) => "few",
            Some(PluralCategory::MANY) => "many",
            _ => "other",
        };
        message[category]
            .as_str()
            .or_else(|| message["other"].as_str())
    }
}

pub struct Messages {
    catalogs: Vec<Catalog>,
}

impl Messages {
    pub fn load() -> Self {
        Self {
            catalogs: EMBEDDED
                .iter()
                .map(|&(tag, json)| Catalog::load(tag, json))
                .collect(),
        }
    }

    pub fn shipped(&self) -> ShippedLocales {
        ShippedLocales::new(
            self.catalogs
                .iter()
                .map(|catalog| catalog.tag.to_owned())
                .collect(),
        )
        .unwrap()
    }

    fn catalog(&self, tag: &str) -> Option<&Catalog> {
        self.catalogs.iter().find(|c| c.tag == tag)
    }

    pub fn text(&self, locale: &Locale, key: &str, args: &[(&str, MessageArg)]) -> String {
        let argument = |name: &str| args.iter().find(|(k, _)| *k == name).map(|(_, v)| v);
        let count = match argument("count") {
            Some(MessageArg::Number(n)) => Some(*n),
            _ => None,
        };
        let lookup = |tag: &str| self.catalog(tag)?.template(key, count);
        let Some(mut rest) = lookup(locale.tag()).or_else(|| lookup("en")) else {
            return key.to_owned();
        };

        let mut result = String::with_capacity(rest.len());
        while let Some((prefix, tail)) = rest.split_once('{') {
            let Some((name, suffix)) = tail.split_once('}') else {
                break;
            };
            result.push_str(prefix);
            match argument(name) {
                Some(MessageArg::Text(value)) => result.push_str(value),
                Some(MessageArg::Number(value)) => result.push_str(&value.to_string()),
                None => result.push_str(&format!("{{{name}}}")),
            }
            rest = suffix;
        }
        result.push_str(rest);
        result
    }
}

#[cfg(test)]
mod tests;
