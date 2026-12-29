use grn_application::errors::ShortcutError;
use grn_domain::settings::{Modifier, Shortcut};
use std::ffi::OsStr;
use tauri_plugin_global_shortcut::{Code, Error, Modifiers, Shortcut as HotKey};

pub(super) fn x11_available(display: Option<&OsStr>) -> bool {
    display.is_some_and(|d| !d.is_empty())
}

fn supported_key(key: Code, os: &str) -> bool {
    // global-hotkey 0.8.0 maps these to F1 on X11 and E on Windows.
    !matches!(
        (key, os),
        (Code::NumLock, "linux") | (Code::NumpadEqual, "windows")
    )
}

pub(super) fn convert(shortcut: &Shortcut) -> Result<HotKey, ShortcutError> {
    let key = shortcut
        .key()
        .parse::<HotKey>()
        .map_err(|_| ShortcutError::Unsupported)?;
    if !key.mods.is_empty() || !supported_key(key.key, std::env::consts::OS) {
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

pub(super) fn change(
    old: Option<HotKey>,
    new: Option<HotKey>,
    mut unregister: impl FnMut(HotKey) -> Result<(), Error>,
    mut register: impl FnMut(HotKey) -> Result<(), Error>,
) -> (Option<HotKey>, Result<(), Error>) {
    if let Some(key) = old
        && let Err(error) = unregister(key)
    {
        return (old, Err(error));
    }
    let Some(new) = new else {
        return (None, Ok(()));
    };
    if let Err(error) = register(new) {
        // On macOS global-hotkey retains failed media keys until unregistered.
        let _ = unregister(new);
        if let Some(key) = old {
            match register(key) {
                Ok(()) => return (old, Err(error)),
                Err(error) => tracing::warn!(%error, "Failed to restore the panel shortcut"),
            }
        }
        return (None, Err(error));
    }
    (Some(new), Ok(()))
}

pub(super) fn registration_error(error: Error) -> ShortcutError {
    tracing::warn!(%error, "Failed to change the panel shortcut");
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
    use std::cell::RefCell;

    #[test]
    fn x11_requires_a_nonempty_display() {
        assert!(!x11_available(None));
        assert!(!x11_available(Some(OsStr::new(""))));
        assert!(x11_available(Some(OsStr::new(":0"))));
    }

    #[test]
    fn rejects_only_keys_mapped_to_a_different_key_on_each_platform() {
        assert!(!supported_key(Code::NumLock, "linux"));
        assert!(supported_key(Code::NumLock, "windows"));
        assert!(supported_key(Code::NumLock, "macos"));
        assert!(!supported_key(Code::NumpadEqual, "windows"));
        assert!(supported_key(Code::NumpadEqual, "linux"));
        assert!(supported_key(Code::NumpadEqual, "macos"));
    }

    #[derive(Debug, PartialEq)]
    enum Call {
        Register(HotKey),
        Unregister(HotKey),
    }
    use Call::{Register, Unregister};

    fn check_change(
        old: Option<HotKey>,
        new: Option<HotKey>,
        steps: impl IntoIterator<Item = (Call, Result<(), &'static str>)>,
        expected: (Option<HotKey>, Result<(), &str>),
    ) {
        let steps = RefCell::new(steps.into_iter());
        let call = |actual| {
            let (expected, result) = steps.borrow_mut().next().expect("unexpected call");
            assert_eq!(actual, expected);
            result.map_err(|message| Error::GlobalHotkey(message.into()))
        };
        let (current, result) = change(
            old,
            new,
            |key| call(Unregister(key)),
            |key| call(Register(key)),
        );
        assert!(steps.into_inner().next().is_none());
        assert_eq!(current, expected.0);
        assert_eq!(
            result.map_err(|error| error.to_string()),
            expected.1.map_err(String::from)
        );
    }

    #[test]
    fn registers_the_first_shortcut() {
        let new = HotKey::new(None, Code::F2);
        check_change(
            None,
            Some(new),
            [(Register(new), Ok(()))],
            (Some(new), Ok(())),
        );
    }

    #[test]
    fn replaces_the_previous_shortcut() {
        let old = HotKey::new(None, Code::F1);
        let new = HotKey::new(None, Code::F2);
        check_change(
            Some(old),
            Some(new),
            [(Unregister(old), Ok(())), (Register(new), Ok(()))],
            (Some(new), Ok(())),
        );
    }

    #[test]
    fn clears_the_shortcut() {
        let old = HotKey::new(None, Code::F1);
        check_change(Some(old), None, [(Unregister(old), Ok(()))], (None, Ok(())));
        check_change(None, None, [], (None, Ok(())));
    }

    #[test]
    fn failed_unregister_keeps_the_previous_shortcut() {
        let old = HotKey::new(None, Code::F1);
        let new = HotKey::new(None, Code::F2);
        check_change(
            Some(old),
            Some(new),
            [(Unregister(old), Err("busy"))],
            (Some(old), Err("busy")),
        );
    }

    #[test]
    fn cleans_up_a_refused_shortcut_before_restoring_the_previous_one() {
        let old = HotKey::new(None, Code::F1);
        let new = HotKey::new(None, Code::F2);
        check_change(
            Some(old),
            Some(new),
            [
                (Unregister(old), Ok(())),
                (Register(new), Err("refused")),
                (Unregister(new), Err("missing")),
                (Register(old), Ok(())),
            ],
            (Some(old), Err("refused")),
        );
    }

    #[test]
    fn failed_restore_leaves_no_shortcut_and_returns_the_original_error() {
        let old = HotKey::new(None, Code::F1);
        let new = HotKey::new(None, Code::F2);
        check_change(
            Some(old),
            Some(new),
            [
                (Unregister(old), Ok(())),
                (Register(new), Err("refused")),
                (Unregister(new), Ok(())),
                (Register(old), Err("restore failed")),
            ],
            (None, Err("refused")),
        );
    }

    #[test]
    fn cleans_up_a_refused_first_shortcut() {
        let new = HotKey::new(None, Code::F2);
        check_change(
            None,
            Some(new),
            [(Register(new), Err("refused")), (Unregister(new), Ok(()))],
            (None, Err("refused")),
        );
    }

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
        for error in [
            Error::from(global_hotkey::Error::AlreadyRegistered(hotkey)),
            Error::from(global_hotkey::Error::FailedToRegister(
                "RegisterEventHotKey failed for KeyK".into(),
            )),
        ] {
            assert_eq!(registration_error(error), ShortcutError::Clash);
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
