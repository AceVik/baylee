//! What the player likes, per kind of question: where the dialog stands, how
//! big it is, what it shows its cards as and in which order.
//!
//! Kept over games and restarts, and apart from the question itself: the
//! words in the search box, the chips and the ticks live as long as their
//! question ([`crate::waiting`]), because a filter left from the last search
//! would hide cards in the next.

use super::frame::{Dock, Frame};
use super::{Placement, SortKey, ViewMode};
use baylee_engine::choice::Pending;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The name a look round the piles is remembered under.
pub const LOOKING: &str = "look";

/// What a player arranged for one kind of question.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Habit {
    /// Its rectangle; `None` for the place the client chooses.
    pub share: Option<Share>,
    /// The edge it stands against.
    pub dock: Option<Dock>,
    /// The shape of its rows.
    pub view: Option<ViewMode>,
    /// The shape of a handful of them ([`super::FEW`]).
    pub few: Option<ViewMode>,
    /// Their order, and whether it runs backwards.
    pub sort: Option<(SortKey, bool)>,
}

/// What a player arranged, by the kind's name ([`kind_name`]).
pub type Habits = BTreeMap<String, Habit>;

/// Reads stored habits and leaves out what this build does not know, so that
/// one row of a newer client never costs the file it stands in.
///
/// # Errors
///
/// Only where the file itself cannot be read.
pub fn lenient<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Habits, D::Error> {
    let serde_json::Value::Object(rows) = serde_json::Value::deserialize(input)? else {
        return Ok(Habits::new());
    };
    Ok(rows
        .into_iter()
        .filter_map(|(kind, row)| Some((kind, serde_json::from_value(row).ok()?)))
        .collect())
}

/// A rectangle as parts of the band, so that it means the same on a window
/// of another size.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Share {
    left: f32,
    top: f32,
    width: f32,
    height: f32,
}

impl Share {
    /// `place` as parts of `band`.
    #[must_use]
    pub fn of(place: Placement, band: (f32, f32)) -> Self {
        let (wide, high) = (band.0.max(1.0), band.1.max(1.0));
        Self {
            left: place.left / wide,
            top: place.top / high,
            width: place.width / wide,
            height: place.height / high,
        }
    }

    /// The rectangle in `band`, inside it whatever is stored.
    #[must_use]
    pub fn within(self, band: (f32, f32)) -> Placement {
        self.holding(band, f32::INFINITY)
    }

    /// The same, but no higher than `most`: what the cards in it need.
    #[must_use]
    pub fn holding(self, band: (f32, f32), most: f32) -> Placement {
        let sane = |part: f32, or: f32| if part.is_finite() { part } else { or };
        Placement {
            left: sane(self.left, 0.0) * band.0,
            top: sane(self.top, 0.0) * band.1,
            width: sane(self.width, 1.0) * band.0,
            height: (sane(self.height, 1.0) * band.1).min(most),
        }
        .fit(band)
    }
}

impl Placement {
    /// The dialog against an edge of the band, `width` wide where that is
    /// the player's to say.
    #[must_use]
    pub fn docked(dock: Dock, band: (f32, f32), width: Option<f32>) -> Self {
        let (least, most) = Frame::COLUMN_BOUNDS;
        let column = width
            .unwrap_or(Frame::COLUMN)
            .clamp(least, most)
            .min(band.0);
        match dock {
            Dock::Left => Self {
                left: 0.0,
                top: 0.0,
                width: column,
                height: band.1,
            },
            Dock::Right => Self {
                left: band.0 - column,
                top: 0.0,
                width: column,
                height: band.1,
            },
            Dock::Bottom => {
                let height = Frame::SHELF.min(band.1);
                Self {
                    left: 0.0,
                    top: band.1 - height,
                    width: band.0,
                    height,
                }
            }
        }
    }
}

/// How near its edge a dialog has to be let go of to stand against it.
const NEAR: f32 = 24.0;

/// The edge a dialog dragged to `at` (the pointer, in the band) would stand
/// against if it were let go of now.
#[must_use]
pub fn dock_at(at: (f32, f32), band: (f32, f32)) -> Option<Dock> {
    if at.0 <= NEAR {
        Some(Dock::Left)
    } else if at.0 >= band.0 - NEAR {
        Some(Dock::Right)
    } else if at.1 >= band.1 - NEAR {
        Some(Dock::Bottom)
    } else {
        None
    }
}

/// The name a kind of question is remembered under: the prompt of a card
/// question, and the question's own kind of every other.
///
/// The engine's names, as the wire writes them, so a kind added there is
/// remembered without a line here.
#[must_use]
pub fn kind_name(question: &Pending) -> String {
    let named = |value: serde_json::Value| match value {
        serde_json::Value::String(name) => Some(name),
        serde_json::Value::Object(map) => map.into_iter().next().map(|(name, _)| name),
        _ => None,
    };
    match question {
        Pending::ChooseCards { prompt, .. } => serde_json::to_value(prompt).ok().and_then(named),
        other => serde_json::to_value(other).ok().and_then(named),
    }
    .unwrap_or_else(|| LOOKING.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::every_question;
    use baylee_core::ids::{ObjectId, PlayerId};
    use baylee_engine::choice::ChoicePrompt;
    use std::collections::BTreeSet;

    const BAND: (f32, f32) = (1700.0, 830.0);

    #[test]
    fn a_row_of_a_newer_client_costs_only_itself() {
        #[derive(Deserialize)]
        struct File {
            #[serde(deserialize_with = "lenient")]
            habits: Habits,
        }
        let read = |text| {
            serde_json::from_str::<File>(text)
                .expect("the file reads")
                .habits
        };
        let habits =
            read(r#"{"habits":{"search":{"dock":"right"},"scry":{"dock":"ceiling"},"look":7}}"#);
        assert_eq!(habits.len(), 1);
        assert_eq!(habits["search"].dock, Some(Dock::Right));
        assert!(read(r#"{"habits":[1]}"#).is_empty());
    }

    #[test]
    fn a_place_means_the_same_on_another_window() {
        let place = Placement {
            left: 340.0,
            top: 83.0,
            width: 850.0,
            height: 581.0,
        };
        let kept = Share::of(place, BAND);
        let same = kept.within(BAND);
        assert!((same.left - place.left).abs() < 0.5, "{same:?}");
        assert!((same.width - place.width).abs() < 0.5, "{same:?}");
        let small = kept.within((1200.0, 700.0));
        assert!((small.left - 240.0).abs() < 0.5, "{small:?}");
        assert!((small.width - 600.0).abs() < 0.5, "{small:?}");
    }

    #[test]
    fn a_stored_place_no_window_has_is_brought_inside() {
        for share in [
            Share {
                left: 9.0,
                top: -3.0,
                width: 0.0,
                height: 80.0,
            },
            Share {
                left: f32::NAN,
                top: f32::INFINITY,
                width: f32::NAN,
                height: f32::NEG_INFINITY,
            },
        ] {
            let place = share.within(BAND);
            assert!(
                place.left >= 0.0 && place.left + place.width <= BAND.0,
                "{place:?}"
            );
            assert!(
                place.top >= 0.0 && place.top + place.height <= BAND.1,
                "{place:?}"
            );
        }
    }

    #[test]
    fn a_docked_dialog_fills_its_edge() {
        let left = Placement::docked(Dock::Left, BAND, None);
        let right = Placement::docked(Dock::Right, BAND, Some(900.0));
        let bottom = Placement::docked(Dock::Bottom, BAND, None);
        assert_eq!((left.left, left.height), (0.0, BAND.1));
        assert_eq!(right.left + right.width, BAND.0);
        assert_eq!(right.width, Frame::COLUMN_BOUNDS.1);
        assert_eq!((bottom.width, bottom.top + bottom.height), BAND);
        for (at, dock) in [
            ((3.0, 400.0), Some(Dock::Left)),
            ((1690.0, 400.0), Some(Dock::Right)),
            ((800.0, 820.0), Some(Dock::Bottom)),
            ((800.0, 4.0), None),
            ((800.0, 400.0), None),
        ] {
            assert_eq!(dock_at(at, BAND), dock, "{at:?}");
        }
    }

    #[test]
    fn every_question_has_a_name_of_its_own() {
        let cards = [ObjectId::new(1, 0), ObjectId::new(2, 0)];
        let names: BTreeSet<String> = every_question(PlayerId::new(0), &cards)
            .iter()
            .map(|asked| kind_name(&asked.question))
            .collect();
        assert_eq!(names.len(), crate::test_support::KINDS, "{names:?}");
        let search = |prompt| {
            kind_name(&Pending::ChooseCards {
                player: PlayerId::new(0),
                options: cards.to_vec(),
                min: 0,
                max: 1,
                prompt,
                total: None,
            })
        };
        assert_eq!(search(ChoicePrompt::SearchLibrary), "SearchLibrary");
        assert_eq!(search(ChoicePrompt::Dredge), "Dredge");
        assert!(!names.contains(LOOKING));
    }
}
