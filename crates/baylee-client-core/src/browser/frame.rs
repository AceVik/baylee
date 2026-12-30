//! How the dialog is cut into its bands: the head, the rail with every pile
//! at the table, the row of controls, the list, what is chosen and the foot,
//! and the slot beside the list for statistics or the assistant.
//!
//! Arithmetic alone, in the units of the canvas the dialog is drawn on.

/// An edge of the band the dialog can be put against.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dock {
    /// The whole height at the left.
    Left,
    /// The whole height at the right.
    Right,
    /// The whole width at the bottom.
    Bottom,
}

/// The rail of piles.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rail {
    /// A name and a count on every row.
    Named,
    /// A mark over a count.
    Marks,
}

/// Where the slot beside the list stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Beside {
    /// Next to the list.
    Next,
    /// Over the list, with a way back: there is no room for both.
    Over,
}

/// What the dialog is drawn as.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Frame {
    /// The rail's kind.
    pub rail: Rail,
    /// Where statistics or the assistant would stand.
    pub beside: Beside,
    /// How wide the list is while that slot is empty.
    pub list: f32,
}

impl Frame {
    /// The head: the zone's picture, its name and the question.
    pub const HEAD: f32 = 64.0;
    /// The row with the search box and what orders the list.
    pub const CONTROLS: f32 = 36.0;
    /// What is chosen, while a question stands.
    pub const TRAY: f32 = 76.0;
    /// The answers, while a question stands.
    pub const FOOT: f32 = 44.0;
    /// The rail with names.
    pub const RAIL: f32 = 176.0;
    /// The rail with marks.
    pub const RAIL_MARKS: f32 = 44.0;
    /// The slot beside the list.
    pub const ASIDE: f32 = 320.0;
    /// A dialog against the left or the right edge: as it opens, and its
    /// bounds.
    pub const COLUMN: f32 = 420.0;
    /// See [`Self::COLUMN`].
    pub const COLUMN_BOUNDS: (f32, f32) = (380.0, 560.0);
    /// A dialog along the bottom.
    pub const SHELF: f32 = 300.0;

    /// Under this width the rail gives up its names.
    const NAMED_FROM: f32 = 720.0;
    /// The least list that leaves the slot room beside it.
    const LIST: f32 = 480.0;

    /// The bands of a dialog `width` wide, against `dock` or free.
    #[must_use]
    pub fn of(width: f32, dock: Option<Dock>) -> Self {
        let column = matches!(dock, Some(Dock::Left | Dock::Right));
        let rail = if column || width < Self::NAMED_FROM {
            Rail::Marks
        } else {
            Rail::Named
        };
        let list = (width - rail.width()).max(0.0);
        let beside = if list - Self::ASIDE >= Self::LIST {
            Beside::Next
        } else {
            Beside::Over
        };
        Self { rail, beside, list }
    }

    /// Everything but the list, from top to bottom.
    #[must_use]
    pub const fn chrome(answering: bool) -> f32 {
        let bands = Self::HEAD + Self::CONTROLS;
        if answering {
            bands + Self::TRAY + Self::FOOT
        } else {
            bands
        }
    }
}

impl Rail {
    /// How wide it is.
    #[must_use]
    pub const fn width(self) -> f32 {
        match self {
            Self::Named => Frame::RAIL,
            Self::Marks => Frame::RAIL_MARKS,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Placement;
    use super::*;

    #[test]
    fn the_dialog_as_it_opens_shows_names_and_has_room_beside_the_list() {
        let frame = Frame::of(Placement::DEFAULT_W, None);
        assert_eq!(frame.rail, Rail::Named);
        assert_eq!(frame.beside, Beside::Next);
        // Half a row at the lower edge says that the list goes on.
        let rows = (Placement::DEFAULT_H - 2.0 - Frame::chrome(true)) / 70.0;
        assert!((7.2..7.8).contains(&rows), "{rows} rows");
    }

    #[test]
    fn a_narrow_dialog_gives_up_names_and_never_its_list() {
        for width in [380.0, 420.0, 560.0, 719.0] {
            let frame = Frame::of(width, None);
            assert_eq!(frame.rail, Rail::Marks, "{width}");
            assert_eq!(frame.beside, Beside::Over, "{width}");
            assert!(frame.list >= 330.0, "{width}: a list of {}", frame.list);
        }
        for width in [900.0, 1400.0] {
            for dock in [Dock::Left, Dock::Right] {
                assert_eq!(Frame::of(width, Some(dock)).rail, Rail::Marks);
            }
            assert_eq!(Frame::of(width, Some(Dock::Bottom)).rail, Rail::Named);
        }
    }

    #[test]
    fn the_smallest_dialog_shows_two_rows_of_an_answer() {
        let rows = (Placement::MIN_H - 2.0 - Frame::chrome(true)) / 70.0;
        assert!(rows >= 1.9, "{rows} rows");
        assert!(Placement::MIN_W >= Frame::COLUMN_BOUNDS.0);
    }
}
