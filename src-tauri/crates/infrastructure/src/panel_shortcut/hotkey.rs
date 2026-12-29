use grn_application::errors::ShortcutError;
use grn_domain::settings::{Modifier, Shortcut};
use tauri_plugin_global_shortcut::{Error, Modifiers, Shortcut as HotKey};

pub(super) fn convert(shortcut: &Shortcut) -> Result<HotKey, ShortcutError> {
    let key = shortcut
        .key()
        .parse::<HotKey>()
        .map_err(|_| ShortcutError::Unsupported)?;
    if !key.mods.is_empty() {
        return Err(ShortcutError::Unsupported);
    }

    let mut modifiers = Modifiers::empty();
    for modifier in shortcut.modifiers() {
        modifiers |= match modifier {
            Modifier::Control => Modifiers::CONTROL,
            Modifier::Alt => Modifiers::ALT,
            Modifier::Shift => Modifiers::SHIFT,
            Modifier::Meta => Modifiers::SUPER,
        };
    }
    Ok(HotKey::new(Some(modifiers), key.key))
}

pub(super) fn registration_error(error: Error) -> ShortcutError {
    // The plugin keeps only the display message from global_hotkey errors.
    match error {
        Error::GlobalHotkey(message)
            if message.starts_with("HotKey already registered")
                || message.starts_with("Unable to register hotkey: RegisterEventHotKey failed") =>
        {
            ShortcutError::Clash
        }
        _ => ShortcutError::Unsupported,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tauri_plugin_global_shortcut::Code;

    #[test]
    fn maps_each_modifier() {
        for (modifier, expected) in [
            (Modifier::Control, Modifiers::CONTROL),
            (Modifier::Alt, Modifiers::ALT),
            (Modifier::Shift, Modifiers::SHIFT),
            (Modifier::Meta, Modifiers::SUPER),
        ] {
            let shortcut = Shortcut::new(vec![modifier], "K".into()).unwrap();
            assert_eq!(
                convert(&shortcut),
                Ok(HotKey::new(Some(expected), Code::KeyK))
            );
        }
    }

    #[test]
    fn parses_keys_and_combines_modifiers() {
        for (key, code) in [
            ("K", Code::KeyK),
            ("KeyK", Code::KeyK),
            ("1", Code::Digit1),
            ("F5", Code::F5),
            ("ArrowUp", Code::ArrowUp),
            ("/", Code::Slash),
        ] {
            let shortcut =
                Shortcut::new(vec![Modifier::Control, Modifier::Shift], key.into()).unwrap();
            let expected = HotKey::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), code);
            assert_eq!(convert(&shortcut), Ok(expected), "{key}");
        }
    }

    #[test]
    fn rejects_unknown_keys_and_embedded_modifiers() {
        for key in ["unknown-key", "shift+a", "ctrl+F5"] {
            let shortcut = Shortcut::new(vec![Modifier::Alt], key.into()).unwrap();
            assert_eq!(convert(&shortcut), Err(ShortcutError::Unsupported), "{key}");
        }
    }

    #[test]
    fn recognizes_windows_x11_and_macos_clashes() {
        let hotkey = HotKey::new(Some(Modifiers::CONTROL), Code::KeyK);
        for message in [
            format!("HotKey already registered: {hotkey:?}"),
            "Unable to register hotkey: RegisterEventHotKey failed for KeyK".into(),
        ] {
            assert_eq!(
                registration_error(Error::GlobalHotkey(message)),
                ShortcutError::Clash
            );
        }
    }

    #[test]
    fn other_failures_are_unsupported() {
        for message in [
            "Unable to register hotkey: no display",
            "Other error: HotKey already registered",
        ] {
            assert_eq!(
                registration_error(Error::GlobalHotkey(message.into())),
                ShortcutError::Unsupported
            );
        }
    }
}
