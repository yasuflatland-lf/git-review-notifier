use pr_nudger_application::view_state::TrayState;
use pr_nudger_infrastructure::os::Os;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrayImage {
    Glyph { dot: bool },
    Count { count: u8, dot: bool },
    Overflow { dot: bool },
    Badge { count: u8 },
    OverflowBadge,
    CannotFetch,
}

#[derive(Debug, PartialEq, Eq)]
pub struct TrayAppearance {
    pub title: Option<String>,
    pub tooltip: Option<(&'static str, u32)>,
    pub image: TrayImage,
}

pub fn appearance(state: &TrayState, os: Os) -> TrayAppearance {
    let count = state.badge.count();
    let activity = state.new_activity && !state.cannot_fetch;
    let dot = activity && os != Os::MacOs;
    let title = match (os, state.cannot_fetch, count) {
        (Os::Windows, _, _) => None,
        (Os::MacOs, _, _) if activity => None,
        (_, true, _) => Some("!".into()),
        (_, _, 0) => None,
        (_, _, 1..=99) => Some(count.to_string()),
        _ => Some("99+".into()),
    };
    let tooltip =
        (os != Os::Linux && !state.cannot_fetch && count > 0).then_some(("tray.tooltip", count));
    let image = match (os, state.cannot_fetch, count) {
        (Os::Windows, true, _) => TrayImage::CannotFetch,
        (Os::Windows, _, 0..=99) => TrayImage::Count {
            count: count as u8,
            dot,
        },
        (Os::Windows, _, _) => TrayImage::Overflow { dot },
        (Os::MacOs, _, 1..=99) if activity => TrayImage::Badge { count: count as u8 },
        (Os::MacOs, _, 100..) if activity => TrayImage::OverflowBadge,
        _ => TrayImage::Glyph { dot },
    };
    TrayAppearance {
        title,
        tooltip,
        image,
    }
}

#[cfg(test)]
mod tests {
    use super::{TrayAppearance, TrayImage, TrayState, appearance};
    use pr_nudger_domain::attention::BadgeCount;
    use pr_nudger_infrastructure::os::Os;

    #[test]
    fn all_states_on_each_platform() {
        for (count, label, active_image) in [
            (0, None, TrayImage::Glyph { dot: false }),
            (1, Some("1"), TrayImage::Badge { count: 1 }),
            (99, Some("99"), TrayImage::Badge { count: 99 }),
            (100, Some("99+"), TrayImage::OverflowBadge),
            (101, Some("99+"), TrayImage::OverflowBadge),
        ] {
            for (new_activity, cannot_fetch, dot) in [
                (false, false, false),
                (true, false, true),
                (false, true, false),
                (true, true, false),
            ] {
                let state = TrayState {
                    badge: BadgeCount::new(count),
                    new_activity,
                    cannot_fetch,
                };
                let title = if cannot_fetch { Some("!") } else { label };
                let tooltip = if cannot_fetch || count == 0 {
                    None
                } else {
                    Some(("tray.tooltip", count))
                };
                let windows_image = if cannot_fetch {
                    TrayImage::CannotFetch
                } else if count >= 100 {
                    TrayImage::Overflow { dot }
                } else {
                    TrayImage::Count {
                        count: count as u8,
                        dot,
                    }
                };
                let mac_title = if dot { None } else { title };
                let mac_image = if dot {
                    active_image.clone()
                } else {
                    TrayImage::Glyph { dot: false }
                };
                for (os, title, tooltip, image) in [
                    (Os::MacOs, mac_title, tooltip, mac_image),
                    (Os::Linux, title, None, TrayImage::Glyph { dot }),
                    (Os::Windows, None, tooltip, windows_image),
                ] {
                    assert_eq!(
                        appearance(&state, os),
                        TrayAppearance {
                            title: title.map(String::from),
                            tooltip,
                            image
                        },
                        "{os:?} {state:?}"
                    );
                }
            }
        }
    }
}
