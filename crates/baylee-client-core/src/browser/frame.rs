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
    pub const RAIL: f32 = 192.0;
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
    pub const LIST: f32 = 480.0;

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

/// The room a handful of cards is laid out in.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Room {
    /// How wide it is.
    pub wide: f32,
    /// How high it is.
    pub high: f32,
    /// The air between two cards, across and down.
    pub gap: f32,
    /// What a card's frame takes beside its picture, both ways.
    pub chrome: f32,
    /// What stands over each block of cards.
    pub heading: f32,
}

/// A handful of cards, large.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Handful {
    /// How many stand in a line.
    pub across: usize,
    /// How wide each picture is.
    pub card: f32,
    /// What all of them take, headings included.
    pub high: f32,
}

impl Handful {
    /// The widest a card is shown in the list: every word on it is read
    /// there.
    pub const WIDEST: f32 = 232.0;

    /// The largest cards that let every block of `blocks` stand in `room`
    /// without scrolling.
    #[must_use]
    pub fn of(blocks: &[usize], room: Room) -> Self {
        #[expect(clippy::cast_precision_loss)] // a handful
        let number = |count: usize| count as f32;
        let most = blocks.iter().copied().max().unwrap_or(1).max(1);
        let headings = number(blocks.len()) * room.heading;
        let laid = |across: usize| {
            let lines: usize = blocks.iter().map(|count| count.div_ceil(across)).sum();
            let lines = number(lines.max(1));
            let fixed = headings + lines * (room.chrome + room.gap);
            let wide = (room.wide - number(across - 1) * room.gap) / number(across) - room.chrome;
            let high = (room.high - fixed) / lines * 63.0 / 88.0;
            // Whole pixels: a line that fits to the last fraction breaks.
            let card = wide.min(high).floor().clamp(1.0, Self::WIDEST);
            Self {
                across,
                card,
                high: fixed + lines * card * 88.0 / 63.0,
            }
        };
        (2..=most).map(laid).fold(laid(1), |best, next| {
            // As large with more of them in a line is the lower dialog.
            if next.card >= best.card - 0.5 {
                next
            } else {
                best
            }
        })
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
    fn a_handful_is_as_large_as_all_of_it_can_stand() {
        let room = Room {
            wide: 800.0,
            high: 518.0,
            gap: 12.0,
            chrome: 8.0,
            heading: 0.0,
        };
        for count in 1..=super::super::FEW {
            let laid = Handful::of(&[count], room);
            assert!(laid.high <= room.high + 0.5, "{count}: {laid:?}");
            let across = laid.across.min(count);
            let wide = across as f32 * (laid.card + room.chrome) + (across - 1) as f32 * room.gap;
            assert!(wide <= room.wide + 0.5, "{count}: {laid:?}");
            assert!(laid.card >= 150.0, "{count} are read: {laid:?}");
        }
        assert_eq!(Handful::of(&[2], room).card, Handful::WIDEST);
        // A phone: one line of them, and it stands above the lower edge.
        let phone = Room {
            wide: 840.0,
            high: 380.0,
            ..room
        };
        let laid = Handful::of(&[4], phone);
        assert_eq!(laid.across, 4);
        assert!(laid.card > 180.0, "{laid:?}");
        // What may be taken over what may not: a line each.
        let two = Handful::of(
            &[2, 3],
            Room {
                heading: 24.0,
                ..room
            },
        );
        assert!(two.high <= room.high + 0.5, "{two:?}");
        assert_eq!(two.across, 3);
    }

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
