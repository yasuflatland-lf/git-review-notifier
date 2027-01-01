use pr_nudger_domain::language::Locale;

/// Text from the message catalogs for the tray menu and the window titles.
pub trait ShellText: Send + Sync {
    /// The message for `key` in `locale`. The messages the shell uses take no arguments.
    fn text(&self, locale: &Locale, key: &str) -> String;
}
