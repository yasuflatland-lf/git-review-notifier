pub(crate) const PANEL_WIDTH: f64 = 377.;
pub(crate) const PANEL_MIN_HEIGHT: f64 = 55.;
pub(crate) const PANEL_MAX_HEIGHT: f64 = 610.;

pub(crate) fn panel_height(height: f64) -> tauri::Result<f64> {
    if !height.is_finite() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Non-finite panel height",
        )
        .into());
    }
    Ok(height.clamp(PANEL_MIN_HEIGHT, PANEL_MAX_HEIGHT))
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::{prelude::*, sample::select};

    #[test]
    fn panel_size_matches_the_window_configuration_and_the_theme() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../../../tauri.conf.json")).unwrap();
        let panel = config["app"]["windows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|window| window["label"] == crate::panel_window::LABEL)
            .expect("missing panel window");
        assert_eq!(panel["width"].as_f64(), Some(PANEL_WIDTH));
        assert_eq!(panel["height"].as_f64(), Some(PANEL_MAX_HEIGHT));

        let theme = include_str!("../../../../src/tokens/theme.css");
        assert!(theme.contains(&format!("--width-panel: {PANEL_WIDTH}px;")));
        assert!(theme.contains(&format!("--max-height-panel: {PANEL_MAX_HEIGHT}px;")));
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: 256,
            failure_persistence: None,
            ..ProptestConfig::default()
        })]

        #[test]
        fn panel_height_stays_within_the_limits(input in prop_oneof![
            proptest::num::f64::ANY.prop_filter("finite", |x| x.is_finite()),
            54.0..=611.0,
            select(vec![54., 55., 56., 609., 610., 611.]),
        ]) {
            let height = panel_height(input).unwrap();
            prop_assert!((55.0..=610.0).contains(&height));
            if (55.0..=610.0).contains(&input) {
                prop_assert_eq!(height, input);
            }
            for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                prop_assert!(panel_height(invalid).is_err());
            }
        }
    }
}
