use pr_nudger_application::errors::ShortcutError;
use pr_nudger_domain::settings::{Modifier, Shortcut};
use pr_nudger_infrastructure::os::Os;
use std::ffi::OsStr;
use tauri_plugin_global_shortcut::{Code, Error, Modifiers, Shortcut as HotKey};

pub(super) fn display_ready(os: Os, display: Option<&OsStr>) -> bool {
    os != Os::Linux || display.is_some_and(|d| !d.is_empty())
}

fn supported_key(key: Code, os: Os) -> bool {
    // global-hotkey 0.8.0 maps these to F1 on X11 and E on Windows.
    !matches!(
        (key, os),
        (Code::NumLock, Os::Linux) | (Code::NumpadEqual, Os::Windows)
    )
}

pub(super) fn convert(shortcut: &Shortcut, os: Os) -> Result<HotKey, ShortcutError> {
    let key = shortcut
        .key()
        .parse::<HotKey>()
        .map_err(|_| ShortcutError::Unsupported)?;
    if !key.mods.is_empty() || !supported_key(key.key, os) {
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
    use proptest::{collection::vec, prelude::*, sample::select};
    use std::cell::RefCell;
    use std::collections::{HashSet, VecDeque};

    #[test]
    fn only_linux_needs_a_display() {
        for os in [Os::MacOs, Os::Windows, Os::Linux] {
            assert_eq!(display_ready(os, None), os != Os::Linux);
            assert_eq!(display_ready(os, Some(OsStr::new(""))), os != Os::Linux);
            assert!(display_ready(os, Some(OsStr::new(":0"))));
        }
    }

    #[test]
    fn rejects_only_keys_mapped_to_a_different_key_on_each_platform() {
        let shortcut = Shortcut::new(vec![Modifier::Control], "NumLock".into()).unwrap();
        for os in [Os::MacOs, Os::Windows, Os::Linux] {
            assert_eq!(supported_key(Code::NumLock, os), os != Os::Linux);
            assert_eq!(supported_key(Code::NumpadEqual, os), os != Os::Windows);
            let expected = match os {
                Os::Linux => Err(ShortcutError::Unsupported),
                Os::MacOs | Os::Windows => Ok(HotKey::new(Some(Modifiers::CONTROL), Code::NumLock)),
            };
            assert_eq!(convert(&shortcut, os), expected, "{os:?}");
        }
    }

    /// What the fake operating system has registered, plus the scripted failures.
    struct Registry {
        registered: HashSet<HotKey>,
        failures: VecDeque<bool>,
        calls: usize,
        first_failure: Option<String>,
    }

    fn next_call(registry: &mut Registry) -> Result<(), Error> {
        registry.calls += 1;
        if registry.failures.pop_front().unwrap_or(false) {
            let message = format!("failure {}", registry.calls);
            registry
                .first_failure
                .get_or_insert_with(|| message.clone());
            return Err(Error::GlobalHotkey(message));
        }
        Ok(())
    }

    impl Registry {
        fn register(&mut self, key: HotKey) -> Result<(), Error> {
            next_call(self)?;
            self.registered.insert(key);
            Ok(())
        }

        fn unregister(&mut self, key: HotKey) -> Result<(), Error> {
            next_call(self)?;
            self.registered.remove(&key);
            Ok(())
        }
    }

    fn shortcut() -> impl Strategy<Value = Option<HotKey>> {
        select(vec![
            None,
            Some(HotKey::new(None, Code::F1)),
            Some(HotKey::new(None, Code::F2)),
            Some(HotKey::new(None, Code::F3)),
        ])
    }

    proptest! {
        #![proptest_config(crate::proptest_config::config(256))]

        #[test]
        fn current_shortcut_matches_the_registry(
            old in shortcut(),
            new in shortcut(),
            failures in vec(any::<bool>(), 0..=5),
        ) {
            let registry = RefCell::new(Registry {
                registered: old.into_iter().collect(),
                failures: failures.into(),
                calls: 0,
                first_failure: None,
            });
            let (current, result) = change(
                old,
                new,
                |key| registry.borrow_mut().unregister(key),
                |key| registry.borrow_mut().register(key),
            );

            let registry = registry.into_inner();
            prop_assert_eq!(registry.registered, current.into_iter().collect::<HashSet<_>>());
            match registry.first_failure {
                None => prop_assert!(result.is_ok()),
                Some(message) => {
                    prop_assert!(result.is_err_and(|error| error.to_string().contains(&message)));
                }
            }
        }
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
                convert(&shortcut, Os::MacOs),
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
            assert_eq!(convert(&shortcut, Os::MacOs), Ok(expected), "{key}");
        }
    }

    #[test]
    fn rejects_unknown_keys_and_embedded_modifiers() {
        for key in ["unknown-key", "shift+a", "ctrl+F5"] {
            let shortcut = Shortcut::new(vec![Modifier::Alt], key.into()).unwrap();
            assert_eq!(
                convert(&shortcut, Os::MacOs),
                Err(ShortcutError::Unsupported),
                "{key}"
            );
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
