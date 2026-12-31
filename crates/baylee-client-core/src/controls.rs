//! How this device is operated: what Settings › Controls stores beside the
//! keys (`docs/client/input.md`).
//!
//! It is the device's and not the account's: which controller lies beside it
//! and whether its screen takes fingers is a fact about the machine. Each
//! field is read leniently, so a value from a later build costs that one
//! choice and nothing around it.

use serde::{Deserialize, Serialize};

use crate::padfamily::PadFamily;
use crate::padmap::Side;

/// Whether targets are laid out for a finger or for a pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    /// As the input used last asks for.
    #[default]
    Auto,
    /// For a mouse or a trackpad, always.
    Mouse,
    /// For fingers, always.
    Touch,
}

impl Layout {
    /// Every choice, in the order the row shows them.
    pub const ALL: [Self; 3] = [Self::Auto, Self::Mouse, Self::Touch];
}

/// Which pictures a controller's buttons have.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pictures {
    /// As the controller itself is recognised.
    #[default]
    Auto,
    /// The letters with A below.
    Letters,
    /// Cross, circle, square and triangle.
    Shapes,
    /// The letters with A on the right.
    LettersRight,
    /// Four dots, the one that is meant filled.
    Dots,
}

impl Pictures {
    /// Every choice, in the order the row shows them.
    pub const ALL: [Self; 5] = [
        Self::Auto,
        Self::Letters,
        Self::Shapes,
        Self::LettersRight,
        Self::Dots,
    ];

    /// The family chosen, or `None` to follow the controller.
    #[must_use]
    pub const fn family(self) -> Option<PadFamily> {
        match self {
            Self::Auto => None,
            Self::Letters => Some(PadFamily::Letters),
            Self::Shapes => Some(PadFamily::Shapes),
            Self::LettersRight => Some(PadFamily::LettersRight),
            Self::Dots => Some(PadFamily::Neutral),
        }
    }
}

/// Which of the two face buttons confirms.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confirms {
    /// The one the controller's own maker confirms with.
    #[default]
    Auto,
    /// The lower one.
    Lower,
    /// The right one.
    Right,
}

impl Confirms {
    /// Every choice, in the order the row shows them.
    pub const ALL: [Self; 3] = [Self::Auto, Self::Lower, Self::Right];

    /// The side chosen, or `None` to follow the controller.
    #[must_use]
    pub const fn side(self) -> Option<Side> {
        match self {
            Self::Auto => None,
            Self::Lower => Some(Side::Lower),
            Self::Right => Some(Side::Right),
        }
    }
}

/// What the page stores.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Controls {
    /// The layout.
    #[serde(deserialize_with = "crate::graphics::lenient")]
    pub layout: Layout,
    /// The controller's pictures.
    #[serde(deserialize_with = "crate::graphics::lenient")]
    pub pictures: Pictures,
    /// The button that confirms.
    #[serde(deserialize_with = "crate::graphics::lenient")]
    pub confirms: Confirms,
}

impl Controls {
    /// Whether nothing was chosen, which a saved file leaves out.
    #[must_use]
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_of_a_later_build_costs_that_choice_alone() {
        let read: Controls =
            serde_json::from_str(r#"{"layout":"voice","pictures":"shapes","confirms":7,"new":1}"#)
                .expect("reads");
        assert_eq!(read.layout, Layout::Auto);
        assert_eq!(read.pictures, Pictures::Shapes);
        assert_eq!(read.confirms, Confirms::Auto);
        let empty: Controls = serde_json::from_str("{}").expect("reads");
        assert!(empty.is_default());
    }

    #[test]
    fn every_choice_comes_back_as_it_was_stored() {
        for layout in Layout::ALL {
            for pictures in Pictures::ALL {
                for confirms in Confirms::ALL {
                    let chosen = Controls {
                        layout,
                        pictures,
                        confirms,
                    };
                    let text = serde_json::to_string(&chosen).expect("encodes");
                    let read: Controls = serde_json::from_str(&text).expect("reads");
                    assert_eq!(read, chosen, "{text}");
                }
            }
        }
    }

    /// Every family can be chosen: a controller that is recognised wrongly is
    /// put right by hand.
    #[test]
    fn every_family_has_a_choice() {
        for family in PadFamily::ALL {
            assert!(
                Pictures::ALL
                    .into_iter()
                    .any(|p| p.family() == Some(family)),
                "{family:?}"
            );
        }
    }
}
