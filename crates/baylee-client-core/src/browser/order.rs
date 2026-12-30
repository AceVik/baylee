//! The order the rows stand in, and the shape they are drawn in.

use super::{BrowseRow, Browser, ObjectId, TypeSet};
use crate::i18n::Phrase;
use std::collections::HashMap;

/// What the browser sorts its rows by.
///
/// Every one of these reads a field the view already projects, so none of it
/// is a rules decision — arithmetic on projected numbers, which is the line
/// `docs/proposals/design.md` §6 draws around what the client may compute for itself.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum SortKey {
    /// The zone's own order, which is the order the cards are in.
    ///
    /// The default, and the only one of the four that is not a sort at all: a
    /// graveyard is a stack of cards in the order they arrived, and that order
    /// is information — it is what "the top card of your graveyard" means.
    #[default]
    Place,
    /// By name — the one on the row, in that name's own alphabet.
    ///
    /// Through [`prose::sort_key`](crate::prose::sort_key), so it is the
    /// reader's alphabet and not the byte order that files every accented
    /// letter above `z`.
    Name,
    /// By mana value.
    ManaValue,
    /// By type, in the order a permanent is usually read: creatures, then
    /// other nonland permanents, then lands, then instants and sorceries.
    Type,
}

impl SortKey {
    /// All four, in the order a control should offer them.
    pub const ALL: [Self; 4] = [Self::Place, Self::Name, Self::ManaValue, Self::Type];

    /// The button's label.
    #[must_use]
    pub const fn label(self) -> Phrase {
        match self {
            Self::Place => Phrase::SortByPlace,
            Self::Name => Phrase::SortByName,
            Self::ManaValue => Phrase::SortByCost,
            Self::Type => Phrase::SortByType,
        }
    }

    /// What it is stored under, never translated.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Place => "place",
            Self::Name => "name",
            Self::ManaValue => "mana_value",
            Self::Type => "type",
        }
    }

    /// The next key round the ring — one button rather than a menu, which is
    /// what four options deserve.
    #[must_use]
    pub fn next(self) -> Self {
        let at = Self::ALL.iter().position(|k| *k == self).unwrap_or(0);
        Self::ALL[(at + 1) % Self::ALL.len()]
    }
}

/// Which shape the same rows are drawn in.
///
/// It changes **nothing** about which cards are on the sheet: the filter, the
/// ticked zones and the sort decide the rows, and this decides how each one is
/// written. That is why it is not a field of [`Browser`] — there is no model
/// question it answers — and why the sheet's own arithmetic stays the detailed
/// row's: `TRAY_ROWS`, `Placement::DEFAULT_H` and `Placement::MIN_H`
/// describe the panel a player opens, and a panel that resized itself when the
/// view changed would move a sheet the player had put somewhere.
///
/// The value lives in the client's settings beside the sheet's rectangle, for
/// the reason `prefer_text_view` does: it is taste, it is worth keeping across
/// launches, and an account is not needed to have it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum ViewMode {
    /// A row is a checkbox, a thumbnail, a name, the cost, the type line and
    /// the pile it is in.
    ///
    /// The default, because the sheet exists to be *chosen from* and choosing
    /// is reading: a fetchland asks which of ninety lands, and the answer is
    /// in the type line and the cost. The other two are for browsing, which is
    /// the rarer half.
    #[default]
    Detailed,
    /// The same list with the asides dropped and the picture doubled.
    ///
    /// For the player who knows the pile and is looking for a card they can
    /// already name by its art.
    Large,
    /// Every card in the zone as a tile, laid out across and wrapped.
    ///
    /// The owner's *"wie auf einer Produktseite"*. It is the one view that
    /// grows sideways, which is why it took a mode to justify: see the module
    /// doc of `hud::tray`, where the list and the grid argue it out.
    Grid,
}

impl ViewMode {
    /// All three, in the order a control should offer them — least card to
    /// most.
    pub const ALL: [Self; 3] = [Self::Detailed, Self::Large, Self::Grid];

    /// The spelling this is stored under, and the only name a mode has.
    ///
    /// There is deliberately no translated label beside it. The three
    /// segments are icons, nothing in the client reads a word for them, and
    /// a `Phrase` nobody renders is prose the i18n tests bless and no player
    /// ever sees — `BrowseTitle` was retired for exactly that. The words
    /// come back with whatever first needs them: a tooltip, the keyboard
    /// map, or the menu the actions bar is about to grow.
    ///
    /// A stored name would not be that label in any case: a label is
    /// translated and this may never be.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Detailed => "detailed",
            Self::Large => "large",
            Self::Grid => "grid",
        }
    }
}

/// One row of the grid: how many tiles fit across `measure`, how wide each
/// one is, and how much air stands between two of them.
///
/// The grid's whole layout, and it is here rather than in the renderer for
/// the reason [`Placement`](super::Placement) is: it is arithmetic, and arithmetic with a
/// window in front of it is arithmetic nobody tests.
///
/// The rule is `seatbar::Density::for_length`'s, applied to cards instead of
/// step tiles: **fit as many as will go at `min`, then grow them together
/// towards `max` and put whatever is left over in the gaps.** Growing into
/// the gaps rather than into the picture is the point — card art has exactly
/// one useful size (see `TRAY_BIG_THUMB_W` in `hud::tray`) and a tile wider
/// than `max` is a blurred card, so the slack has to go somewhere that is not
/// the card.
///
/// At least one column always comes back, even from a measure narrower than
/// one tile: a sheet dragged to its floor shows a card that overhangs by a
/// few pixels, which the list's own clip takes, and a grid of zero columns
/// would be a blank panel with a hundred cards behind it.
#[must_use]
pub fn grid_across(measure: f32, min: f32, max: f32, gap: f32) -> (usize, f32, f32) {
    // `+ gap` on both sides is the fencepost: n tiles have n-1 gaps, so
    // measuring in "tile plus gap" units over-counts by exactly one gap and
    // the numerator has to carry it too.
    let across = (((measure + gap) / (min + gap)).floor() as usize).max(1);
    #[allow(clippy::cast_precision_loss)]
    let n = across as f32;
    let each = ((measure - (n - 1.0) * gap) / n).clamp(min, max);
    // Only a capped row has anything left over, and a single column has no
    // gap to put it in — so both of those keep the gap they were given and
    // the row simply ends short of the right edge, which is what a last row
    // of three tiles does anyway.
    let air = if across > 1 && each >= max {
        ((measure - n * each) / (n - 1.0)).max(gap)
    } else {
        gap
    };
    (across, each, air)
}

impl serde::Serialize for SortKey {
    fn serialize<S: serde::Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.serialize_str(self.name())
    }
}

/// Lenient for [`ViewMode`]'s reason: a key this build does not know is the
/// default and refuses no file.
impl<'de> serde::Deserialize<'de> for SortKey {
    fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        let said = String::deserialize(input)?;
        Ok(Self::ALL
            .into_iter()
            .find(|key| key.name() == said)
            .unwrap_or_default())
    }
}

impl serde::Serialize for ViewMode {
    fn serialize<S: serde::Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.serialize_str(self.name())
    }
}

/// A name this build does not know is read as the default, not as a refusal.
///
/// The derived reader would answer an unknown variant with an error, and the
/// client's settings store is `serde_json::from_str(…).ok().unwrap_or_default()`
/// — so one view mode retired in a later build would take that player's sheet
/// placement, their language and their remembered address down with it. That
/// is exactly the hole `Keymap` fell into over a retired action, written out
/// here before it can be fallen into a second time.
impl<'de> serde::Deserialize<'de> for ViewMode {
    fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        let said = String::deserialize(input)?;
        Ok(Self::ALL
            .into_iter()
            .find(|mode| mode.name() == said)
            .unwrap_or_default())
    }
}

/// Where a type line sits in [`SortKey::Type`]'s order.
///
/// A permanent is several types at once, so this is a precedence and not a
/// lookup — the same shape as `board::lane_of`, and for the same reason.
fn type_rank(types: TypeSet) -> u8 {
    if types.contains(TypeSet::CREATURE) {
        0
    } else if types.contains(TypeSet::LAND) {
        3
    } else if types.contains(TypeSet::INSTANT) || types.contains(TypeSet::SORCERY) {
        4
    } else {
        1
    }
}

impl Browser {
    /// What the rows are sorted by.
    #[must_use]
    pub const fn sort(&self) -> SortKey {
        self.sort
    }

    /// Whether the sort runs backwards.
    #[must_use]
    pub const fn descending(&self) -> bool {
        self.descending
    }

    /// Sets the key, leaving the direction alone.
    pub const fn sort_by(&mut self, key: SortKey) {
        self.sort = key;
        self.named_for_choice = false;
    }

    /// One button's worth: the next key, and back to ascending with it.
    ///
    /// The direction resets because a key and a direction are one control
    /// here, and carrying "descending" from mana value into name would answer
    /// a question the player did not ask again.
    pub fn cycle_sort(&mut self) {
        self.sort = self.sort.next();
        self.named_for_choice = false;
        self.descending = false;
    }

    /// Sorts as the player likes it for this kind of question.
    pub const fn sort_as(&mut self, key: SortKey, descending: bool) {
        self.sort = key;
        self.descending = descending;
        self.named_for_choice = false;
    }

    /// Turns the current sort round.
    pub const fn reverse(&mut self) {
        self.descending = !self.descending;
    }

    /// Puts the rows in the order the sort control asks for.
    ///
    /// Zone always wins, whatever the key: the tabs are the panel's first
    /// structure, and a list that interleaved a graveyard with an exile
    /// because both hold a two-drop would have thrown that away. Within a
    /// zone, the key decides, and every key falls back to the zone's own
    /// order — so the sort is total and two runs of it agree, which a sort on
    /// a `Vec` of equal keys does not otherwise guarantee.
    pub(super) fn arrange(&self, rows: &mut [BrowseRow]) {
        if self.sort == SortKey::Place && !self.descending {
            return;
        }
        // The zone's own order, captured before anything moves: `sort_by` is
        // stable, but the descending pass reverses within a key and would
        // otherwise turn "the order they arrived in" upside down as a side
        // effect of asking for Z–A.
        let places: HashMap<ObjectId, usize> = rows
            .iter()
            .enumerate()
            .map(|(at, row)| (row.id, at))
            .collect();
        let place = |row: &BrowseRow| places.get(&row.id).copied().unwrap_or(0);
        // Folded once per row and not once per comparison, which is the same
        // reason `places` is a map: a sort asks its key n log n times.
        let keys: HashMap<ObjectId, String> = if self.sort == SortKey::Name {
            rows.iter()
                .map(|row| (row.id, crate::prose::sort_key(&row.name)))
                .collect()
        } else {
            HashMap::new()
        };
        let key = |row: &BrowseRow| keys.get(&row.id).map_or("", String::as_str);
        rows.sort_by(|a, b| {
            let zone = a.zone.cmp(&b.zone);
            if zone != std::cmp::Ordering::Equal {
                return zone;
            }
            let within = match self.sort {
                // The place *is* the key here, not the tie-break, or asking
                // for the pile upside down would compare equal and do nothing.
                SortKey::Place => place(a).cmp(&place(b)),
                SortKey::Name => key(a).cmp(key(b)),
                SortKey::ManaValue => a.mana_value.cmp(&b.mana_value),
                SortKey::Type => type_rank(a.types).cmp(&type_rank(b.types)),
            };
            let within = if self.descending {
                within.reverse()
            } else {
                within
            };
            within.then_with(|| place(a).cmp(&place(b)))
        });
    }
}
