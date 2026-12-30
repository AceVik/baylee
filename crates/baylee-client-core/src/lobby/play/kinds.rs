//! What a table plays, as the page offers it: the game types a host picks one
//! of ([`Kind`]) and the modes he adds ([`ModeRow`]), with their order, their
//! words and what their pictures show.
//!
//! How many seats a type takes, how it divides them and which modes go with it
//! are core's ([`GameType`]); this asks and never says. A type the gateway in
//! use does not open ([`Hosts::opens`]) is not shown. A type is added by one
//! entry in [`KINDS`]' list and its phrases; one that asks something of its
//! own names its questions there, and [`super::own`] answers them.

use super::own::Own;
use crate::i18n::Phrase;
use crate::lobby::gateway_info::Hosts;
use crate::lobby::{MAX_CHAIRS, MIN_CHAIRS};
use baylee_cards::draft::ProductKind;
use baylee_core::preset::{GameType, RoomSetup, TableMode, TableModes};

/// Who fights whom in a type's picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Foes {
    /// Everybody of another team, and without teams everybody.
    Sides,
    /// The two across the ring.
    Across,
    /// Whoever wears the crown, and nobody else.
    Crown,
    /// Nobody it could show: nobody plays yet, or nobody knows.
    Unknown,
}

/// Which packs a type opens. It is started on the draft's own page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Packs {
    /// Three of one set, passed round the table.
    Draft,
    /// Six for each player, who builds at once.
    Sealed,
    /// One each of three sets, passed round the table.
    Chaos,
}

impl Packs {
    /// What the draft's page calls it, and what a gateway has to name before
    /// it is offered. An ordinary draft is the page itself.
    #[must_use]
    pub const fn product(self) -> Option<ProductKind> {
        match self {
            Self::Draft => None,
            Self::Sealed => Some(ProductKind::Sealed),
            Self::Chaos => Some(ProductKind::Chaos),
        }
    }
}

/// One answer's row.
#[derive(Clone, Copy, Debug)]
pub struct KindRow {
    /// The answer.
    pub kind: Kind,
    /// The game types it stands for; what opens packs has none.
    pub types: &'static [GameType],
    /// The packs it opens, on the draft's page.
    pub packs: Option<Packs>,
    /// Its name.
    pub name: Phrase,
    /// One line for somebody who never played it.
    pub about: Phrase,
    /// How many chairs its little picture shows.
    pub shown: usize,
    /// The lines of its picture.
    pub foes: Foes,
    /// The chairs that wear a crown, by their place from the player's own.
    pub crowned: &'static [usize],
    /// Each chair's side, where the type itself says it and core therefore
    /// puts no team on a chair; a smaller table takes the first ones.
    pub camps: &'static [u8],
    /// What this type alone asks for, under the tiles.
    pub own: &'static [Own],
}

/// What a row says that says nothing of it.
const PLAIN: KindRow = KindRow {
    kind: Kind::FreeForAll,
    types: &[],
    packs: None,
    name: Phrase::KindFreeForAll,
    about: Phrase::KindFreeForAllAbout,
    shown: 4,
    foes: Foes::Sides,
    crowned: &[],
    camps: &[],
    own: &[],
};

/// Makes [`Kind`], [`KINDS`] and [`Kind::ALL`] of one list, so that a type is
/// added by its entry and its two phrases and by nothing else.
macro_rules! kinds {
    ($($(#[$about:meta])* $kind:ident {
        $($field:ident: $value:expr),* $(,)?
    })*) => {
        /// One answer to "What are we playing?". A table has exactly one.
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub enum Kind {
            $($(#[$about])* $kind,)*
        }

        impl Kind {
            /// Every type, in the order a player is offered them.
            pub const ALL: [Self; [$(stringify!($kind)),*].len()] = [$(Self::$kind),*];
        }

        /// Every type's row, in the same order.
        pub const KINDS: [KindRow; Kind::ALL.len()] = [$(KindRow {
            kind: Kind::$kind,
            $($field: $value,)*
            ..PLAIN
        }),*];
    };
}

kinds! {
    /// Everybody for themselves; two of them are a duel.
    #[default]
    FreeForAll {
        types: &[GameType::Duel, GameType::FreeForAll],
        name: Phrase::KindFreeForAll,
        about: Phrase::KindFreeForAllAbout,
    }
    /// Two or more teams.
    Teams {
        types: &[GameType::Teams],
        name: Phrase::KindTeams,
        about: Phrase::KindTeamsAbout,
        shown: 6,
    }
    /// Two pairs, each with one turn and one life total (CR 810).
    Giant {
        types: &[GameType::TwoHeadedGiant],
        name: Phrase::KindGiant,
        about: Phrase::KindGiantAbout,
    }
    /// Five in a ring, the two across from each its enemies.
    Star {
        types: &[GameType::Star],
        name: Phrase::KindStar,
        about: Phrase::KindStarAbout,
        shown: 5,
        foes: Foes::Across,
    }
    /// Everybody against a Baron, whom one of them secretly helps.
    Traitor {
        types: &[GameType::Traitor],
        name: Phrase::KindTraitor,
        about: Phrase::KindTraitorAbout,
        shown: 5,
        foes: Foes::Crown,
        crowned: &[2],
        own: &[Own::BaronLife, Own::Truce],
    }
    /// Teams nobody knows at first, his own included.
    Hidden {
        types: &[GameType::HiddenTeams],
        name: Phrase::HiddenTeams,
        about: Phrase::KindHiddenAbout,
        shown: 6,
        foes: Foes::Unknown,
        own: &[Own::Sizes, Own::Depth],
    }
    /// Two teams of three, each with its Emperor in the middle (CR 809).
    Emperor {
        types: &[GameType::Emperor],
        name: Phrase::RoleEmperor,
        about: Phrase::KindEmperorAbout,
        shown: 6,
        crowned: &[1, 4],
        own: &[Own::Range],
    }
    /// One against all the others together (CR 904).
    Archenemy {
        types: &[GameType::Archenemy],
        name: Phrase::Archenemy,
        about: Phrase::KindArchenemyAbout,
        foes: Foes::Crown,
        crowned: &[2],
        camps: &[1, 1, 2, 1],
        own: &[Own::Boss, Own::BossLife],
    }
    /// A booster draft.
    Draft {
        packs: Some(Packs::Draft),
        name: Phrase::DraftRegular,
        about: Phrase::KindDraftAbout,
        shown: 8,
        foes: Foes::Unknown,
    }
    /// Decks built from opened packs.
    Sealed {
        packs: Some(Packs::Sealed),
        name: Phrase::DraftSealed,
        about: Phrase::KindSealedAbout,
        shown: 8,
        foes: Foes::Unknown,
    }
    /// A booster draft of three sets.
    Chaos {
        packs: Some(Packs::Chaos),
        name: Phrase::DraftChaos,
        about: Phrase::KindChaosAbout,
        shown: 8,
        foes: Foes::Unknown,
    }
}

impl KindRow {
    /// Whether `hosts` opens tables of it. Whether a gateway opens its packs
    /// the draft's page knows.
    #[must_use]
    pub fn offered(&self, hosts: &Hosts) -> bool {
        self.types.iter().any(|kind| hosts.opens(*kind))
    }
}

impl Kind {
    /// The type a room plays: what it names, or what its old flag and its
    /// teams (`divided`) say.
    #[must_use]
    pub fn of_room(setup: &RoomSetup, divided: bool) -> Self {
        let named = |kind: GameType| {
            let row = KINDS.iter().find(|row| row.types.contains(&kind));
            row.map_or(Self::FreeForAll, |row| row.kind)
        };
        named(GameType::resolve(
            MAX_CHAIRS,
            divided,
            setup.two_headed_giant,
            setup.game_type.as_ref(),
        ))
    }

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
        let blocks = |size: usize| {
            let side = |at| u8::try_from(at / size + 1).unwrap_or(0);
            (0..chairs).map(side).collect()
        };
        if self == Self::Teams && teams > 2 {
            return blocks(chairs.div_ceil(teams));
        }
        if let Some(camps) = self.row().camps.get(..chairs)
            && !camps.is_empty()
        {
            return camps.to_vec();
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
pub const MODES: [ModeRow; 3] = [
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
    ModeRow {
        mode: TableMode::SameDeck,
        name: Phrase::ModeSameDeck,
        about: Phrase::ModeSameDeckAbout,
        playing: None,
        said: Phrase::ModeSameDeckSaid,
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
            assert!(row.crowned.iter().all(|at| *at < row.shown));
            assert!(row.types.is_empty() || row.kind.game(row.shown).is_some());
            assert_eq!(row.types.is_empty(), row.packs.is_some(), "one of the two");
        }
        assert_eq!(MODES.map(|row| row.mode), TableMode::ALL);
        let hosted: Vec<Kind> = KINDS
            .iter()
            .filter(|row| row.offered(&Hosts::here()))
            .map(|row| row.kind)
            .collect();
        assert_eq!(
            hosted,
            [
                Kind::FreeForAll,
                Kind::Teams,
                Kind::Giant,
                Kind::Star,
                Kind::Traitor,
                Kind::Hidden,
                Kind::Emperor,
                Kind::Archenemy
            ]
        );
    }

    /// What a page offers, a gateway takes: every type with every number of
    /// chairs, division, common format and set of modes it lets a host pick.
    #[test]
    fn every_table_the_rows_offer_is_one_core_accepts() {
        let mut seen = 0;
        for row in KINDS.iter().filter(|row| row.offered(&Hosts::here())) {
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
        assert_eq!(
            seen,
            (7 + 7 + 1 + 1 + 5 + 7 + 1 + 2) * 7 * (1 << MODES.len())
        );
    }

    #[test]
    fn a_team_sits_side_by_side_and_three_are_of_one_size() {
        assert_eq!(Kind::Teams.sides(5, 2), [1, 1, 1, 2, 2]);
        assert_eq!(Kind::Teams.sides(6, 3), [1, 1, 2, 2, 3, 3]);
        assert_eq!(Kind::Teams.sides(8, 4), [1, 1, 2, 2, 3, 3, 4, 4]);
        assert_eq!(Kind::Giant.sides(4, 2), [1, 1, 2, 2]);
        assert_eq!(Kind::FreeForAll.sides(3, 2), [0, 0, 0]);
        assert_eq!(Kind::Draft.sides(8, 2), [0; 8]);
        assert_eq!(Kind::Emperor.sides(6, 2), [1, 1, 1, 2, 2, 2]);
        assert_eq!(Kind::Hidden.sides(6, 2), [0; 6], "nobody knows them");
    }

    #[test]
    fn a_number_it_does_not_take_goes_to_the_nearest() {
        assert_eq!(Kind::Giant.nearest(8), 4);
        assert_eq!(Kind::Teams.nearest(7), 7);
        assert_eq!(Kind::FreeForAll.game(2), Some(GameType::Duel));
        assert_eq!(Kind::FreeForAll.game(3), Some(GameType::FreeForAll));
    }
}
