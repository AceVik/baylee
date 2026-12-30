//! What a table plays, as the page offers it: the game types a host picks one
//! of ([`Kind`]) and the modes he adds ([`ModeRow`]), with their order, their
//! words and what their pictures show.
//!
//! How many seats a type takes, how it divides them and which modes go with it
//! are core's ([`GameType`]); this asks and never says. A type no host opens
//! ([`GameType::hosted`]) is not shown.

use super::game_type::GameType;
use crate::i18n::Phrase;
use crate::lobby::{MAX_CHAIRS, MIN_CHAIRS};
use baylee_core::preset::{TableMode, TableModes};

/// One answer to "What are we playing?". A table has exactly one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Everybody for themselves; two of them are a duel.
    #[default]
    FreeForAll,
    /// Two or more teams.
    Teams,
    /// Two pairs, each with one turn and one life total (CR 810).
    Giant,
    /// A booster draft, which has a page of its own.
    Draft,
}

/// One answer's row.
#[derive(Clone, Copy, Debug)]
pub struct KindRow {
    /// The answer.
    pub kind: Kind,
    /// The game types it stands for; a draft is none.
    pub types: &'static [GameType],
    /// Its name.
    pub name: Phrase,
    /// One line for somebody who never played it.
    pub about: Phrase,
    /// How many chairs its little picture shows.
    pub shown: usize,
}

/// Every answer, in the order a player is offered them.
pub const KINDS: [KindRow; 4] = [
    KindRow {
        kind: Kind::FreeForAll,
        types: &[GameType::Duel, GameType::FreeForAll],
        name: Phrase::KindFreeForAll,
        about: Phrase::KindFreeForAllAbout,
        shown: 4,
    },
    KindRow {
        kind: Kind::Teams,
        types: &[GameType::Teams],
        name: Phrase::KindTeams,
        about: Phrase::KindTeamsAbout,
        shown: 6,
    },
    KindRow {
        kind: Kind::Giant,
        types: &[GameType::TwoHeadedGiant],
        name: Phrase::KindGiant,
        about: Phrase::KindGiantAbout,
        shown: 4,
    },
    KindRow {
        kind: Kind::Draft,
        types: &[],
        name: Phrase::KindDraft,
        about: Phrase::KindDraftAbout,
        shown: 8,
    },
];

impl KindRow {
    /// Whether a host opens tables of it. A draft is started on its own page.
    #[must_use]
    pub fn hosted(&self) -> bool {
        self.types.iter().any(|kind| kind.hosted())
    }
}

impl Kind {
    /// Its row.
    #[must_use]
    pub const fn row(self) -> &'static KindRow {
        &KINDS[self as usize]
    }

    /// The game type `chairs` of it play.
    #[must_use]
    pub fn game(self, chairs: usize) -> Option<GameType> {
        let takes = |kind: &&GameType| kind.seat_bounds().contains(&chairs);
        self.row().types.iter().find(takes).copied()
    }

    /// The numbers of chairs it takes, the fewest first.
    pub fn seats(self) -> impl Iterator<Item = usize> {
        (MIN_CHAIRS..=MAX_CHAIRS).filter(move |chairs| self.game(*chairs).is_some())
    }

    /// The nearest number of chairs it takes, the smaller of two as near.
    #[must_use]
    pub fn nearest(self, chairs: usize) -> usize {
        self.seats()
            .min_by_key(|seats| (seats.abs_diff(chairs), *seats))
            .unwrap_or(chairs)
    }

    /// Whether `mode` can be switched on beside it.
    #[must_use]
    pub fn takes(self, mode: TableMode) -> bool {
        let mut modes = TableModes::default();
        modes.switch(mode, true);
        self.row()
            .types
            .iter()
            .any(|kind| kind.compatible_modes(&modes))
    }

    /// Into how many teams `chairs` may be divided, two first; empty where
    /// the type has none to choose. Three and more are of one size.
    #[must_use]
    pub const fn divisions(self, chairs: usize) -> &'static [usize] {
        match (self, chairs) {
            (Self::Teams, 6) => &[2, 3],
            (Self::Teams, 8) => &[2, 4],
            (Self::Teams, _) => &[2],
            _ => &[],
        }
    }

    /// Each chair's team, from one, and zero for a chair on its own. A team
    /// sits side by side.
    #[must_use]
    pub fn sides(self, chairs: usize, teams: usize) -> Vec<u8> {
        if self == Self::Teams && teams > 2 {
            let size = chairs.div_ceil(teams);
            let side = |at| u8::try_from(at / size + 1).unwrap_or(0);
            return (0..chairs).map(side).collect();
        }
        let teams = self
            .game(chairs)
            .and_then(|kind| kind.initial_teams(chairs));
        teams.map_or_else(
            || vec![0; chairs],
            |teams| teams.into_iter().map(Option::unwrap_or_default).collect(),
        )
    }

    /// Whether a team has one life total and one turn.
    #[must_use]
    pub const fn shares_life(self) -> bool {
        matches!(self, Self::Giant)
    }
}

/// One mode's row.
#[derive(Clone, Copy, Debug)]
pub struct ModeRow {
    /// The mode.
    pub mode: TableMode,
    /// Its name.
    pub name: Phrase,
    /// One line for somebody who never played it.
    pub about: Phrase,
    /// The line in its place while it is on, where there is more to say.
    pub playing: Option<Phrase>,
    /// It in the table's sentence, after "with".
    pub said: Phrase,
}

/// Every mode, in the order a player is offered them.
pub const MODES: [ModeRow; 2] = [
    ModeRow {
        mode: TableMode::Planechase,
        name: Phrase::ModePlanechase,
        about: Phrase::ModePlanechaseAbout,
        playing: Some(Phrase::ModePlanesHelp),
        said: Phrase::ModePlanechase,
    },
    ModeRow {
        mode: TableMode::FiveLands,
        name: Phrase::ModeFiveLands,
        about: Phrase::ModeFiveLandsAbout,
        playing: None,
        said: Phrase::ModeFiveLandsSaid,
    },
];

/// The formats offered beside each other, the most played first. Every other
/// one is on the sheet behind "several formats".
pub const COMMON_FORMATS: [(&str, Phrase); 7] = [
    ("commander", Phrase::DecksCommander),
    ("standard", Phrase::DecksStandard),
    ("pioneer", Phrase::DecksPioneer),
    ("modern", Phrase::DecksModern),
    ("legacy", Phrase::DecksLegacy),
    ("pauper", Phrase::DecksPauper),
    ("highlander", Phrase::DecksHighlander),
];

/// What a deck of `format` starts at, playing for itself (CR 103.4 and the
/// formats' own rules).
#[must_use]
pub fn format_life(format: &str) -> i32 {
    match format {
        "commander" | "predh" => 40,
        "paupercommander" => 30,
        "brawl" | "standardbrawl" | "competitivebrawl" | "tlr" => 25,
        _ => 20,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lobby::play::TableDraft;

    #[test]
    fn a_row_stands_in_its_kind_s_place() {
        for (at, row) in KINDS.iter().enumerate() {
            assert_eq!(row.kind as usize, at);
            assert!(row.kind == Kind::Draft || row.hosted());
            assert!(row.types.is_empty() || row.kind.game(row.shown).is_some());
        }
        assert_eq!(MODES.map(|row| row.mode), TableMode::ALL);
    }

    /// What a page offers, a gateway takes: every type with every number of
    /// chairs, division, common format and set of modes it lets a host pick.
    #[test]
    fn every_table_the_rows_offer_is_one_core_accepts() {
        let mut seen = 0;
        for row in KINDS.iter().filter(|row| row.hosted()) {
            for chairs in row.kind.seats() {
                for (format, _) in COMMON_FORMATS {
                    for modes in 0..1 << MODES.len() {
                        let mut draft = TableDraft::with_decks(format);
                        draft.play(row.kind);
                        draft.seat(chairs);
                        for (at, mode) in MODES.iter().enumerate() {
                            if modes >> at & 1 == 1 && row.kind.takes(mode.mode) {
                                draft.modes.switch(mode.mode, true);
                            }
                        }
                        assert_eq!(draft.players, chairs);
                        assert_eq!(draft.setup().validate(chairs), Ok(()), "{draft:?}");
                        seen += 1;
                    }
                }
            }
        }
        assert_eq!(seen, (7 + 7 + 1) * 7 * 4);
    }

    #[test]
    fn a_team_sits_side_by_side_and_three_are_of_one_size() {
        assert_eq!(Kind::Teams.sides(5, 2), [1, 1, 1, 2, 2]);
        assert_eq!(Kind::Teams.sides(6, 3), [1, 1, 2, 2, 3, 3]);
        assert_eq!(Kind::Teams.sides(8, 4), [1, 1, 2, 2, 3, 3, 4, 4]);
        assert_eq!(Kind::Giant.sides(4, 2), [1, 1, 2, 2]);
        assert_eq!(Kind::FreeForAll.sides(3, 2), [0, 0, 0]);
        assert_eq!(Kind::Draft.sides(8, 2), [0; 8]);
    }

    #[test]
    fn a_number_it_does_not_take_goes_to_the_nearest() {
        assert_eq!(Kind::Giant.nearest(8), 4);
        assert_eq!(Kind::Teams.nearest(7), 7);
        assert_eq!(Kind::FreeForAll.game(2), Some(GameType::Duel));
        assert_eq!(Kind::FreeForAll.game(3), Some(GameType::FreeForAll));
    }
}
