use std::{
    sync::Mutex,
    time::{Duration, Instant},
};
use tauri::tray::MouseButtonState;

#[derive(Default)]
pub(crate) struct PanelClick(Mutex<Click>);

#[derive(Default)]
struct Click {
    blur: Option<Instant>,
    down: Option<Instant>,
}

impl PanelClick {
    pub(crate) fn blurred(&self) {
        self.0.lock().unwrap().blur = Some(Instant::now());
    }

    pub(crate) fn should_toggle(&self, button: MouseButtonState) -> bool {
        self.0.lock().unwrap().should_toggle(button, Instant::now())
    }
}

impl Click {
    // A tray press may blur and hide the panel before Down or between Down and Up.
    // Keep that decision through a long press. Linux can send Up alone.
    fn should_toggle(&mut self, button: MouseButtonState, now: Instant) -> bool {
        if button == MouseButtonState::Down {
            self.down = Some(now);
            return false;
        }
        let press = self.down.take().unwrap_or(now);
        self.blur
            .take()
            .is_none_or(|blur| press.saturating_duration_since(blur) >= Duration::from_millis(250))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::{collection::vec, prelude::*, sample::select};

    #[derive(Clone, Debug)]
    enum Event {
        Down,
        Up,
        Blur,
    }

    fn event() -> impl Strategy<Value = (Event, u64)> {
        (
            select(vec![Event::Down, Event::Up, Event::Blur]),
            select(vec![0, 10, 249, 250, 1000]),
        )
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: 256,
            failure_persistence: None,
            ..ProptestConfig::default()
        })]

        #[test]
        fn a_click_toggles_unless_blur_closed_the_panel(events in vec(event(), 1..=8)) {
            let mut click = Click::default();
            let start = Instant::now();
            let mut elapsed = 0;
            let mut down = None;
            let mut blur = None;
            for (event, delay) in events {
                elapsed += delay;
                let now = start + Duration::from_millis(elapsed);
                match event {
                    Event::Blur => {
                        click.blur = Some(now);
                        blur = Some(elapsed);
                    }
                    Event::Down => {
                        down = Some(elapsed);
                        prop_assert!(!click.should_toggle(MouseButtonState::Down, now));
                    }
                    Event::Up => {
                        let press = down.take().unwrap_or(elapsed);
                        let expected = blur.take().is_none_or(|time| press >= time + 250);
                        prop_assert_eq!(click.should_toggle(MouseButtonState::Up, now), expected);
                    }
                }
            }
        }
    }
}
