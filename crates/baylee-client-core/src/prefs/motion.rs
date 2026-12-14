//! Personal animation pace. Reduced motion takes precedence without losing the choice.

/// Visual time relative to real time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MotionSpeed {
    /// Half speed.
    Slow,
    /// The original pace.
    #[default]
    Normal,
    /// One and a half times as fast.
    Fast,
    /// Double speed.
    Double,
}

impl MotionSpeed {
    /// Ordered stops for keyboard, pointer and touch.
    pub const ALL: [Self; 4] = [Self::Slow, Self::Normal, Self::Fast, Self::Double];

    /// Apply to a frame delta, never to the wall clock or accumulated time.
    #[must_use]
    pub const fn factor(self) -> f32 {
        match self {
            Self::Slow => 0.5,
            Self::Normal => 1.0,
            Self::Fast => 1.5,
            Self::Double => 2.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs::Preferences;

    #[test]
    fn older_and_invalid_speeds_preserve_the_accessibility_switch() {
        for raw in [
            r#"{"reduce_motion":true}"#,
            r#"{"reduce_motion":true,"motion_speed":"warp"}"#,
        ] {
            let prefs = Preferences::from_json(raw);
            assert!(prefs.reduce_motion);
            assert_eq!(prefs.motion_speed, MotionSpeed::Normal);
        }
        for speed in MotionSpeed::ALL {
            let prefs = Preferences {
                motion_speed: speed,
                reduce_motion: true,
                ..Default::default()
            };
            let encoded = serde_json::to_string(&prefs).unwrap();
            let read = Preferences::from_json(&encoded);
            assert_eq!(read.motion_speed, speed);
            assert!(read.reduce_motion);
        }
    }
}
