use tauri::utils::platform::Target;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    MacOs,
    Windows,
    Linux,
}

impl Os {
    /// The operating system this binary was built for. Anything that is neither macOS nor Windows is `Linux`.
    pub fn current() -> Self {
        match Target::current() {
            Target::MacOS => Self::MacOs,
            Target::Windows => Self::Windows,
            _ => Self::Linux,
        }
    }
}
