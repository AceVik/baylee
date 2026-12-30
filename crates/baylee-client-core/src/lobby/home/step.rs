//! Play's step: the same table from close, with the three ways to a game on
//! it and one sheet with the tables that wait for players.
//!
//! The numbers are per cent of the close view, which is as large as the
//! home's master and lies in the window the same way
//! (`art/baylee/lobby/README.md`).

use super::fit::Area;
use super::places::{Carrier, Ellipse, Material, Step, What};
use super::plane::Tilt;
use crate::i18n::{Lang, Phrase};
use crate::lobby::{GameSummary, play, shelf, strips};

/// A thing on the close table: a kind of game.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind {
    /// The deck box: a table of one's own.
    Table,
    /// The card packs: a draft.
    Draft,
    /// The bell: a game against the house.
    House,
}

/// Where the sheet of open tables lies: its sides, its upper edge, and the
/// furthest its lower edge goes.
pub const SHEET: Area = Area::of(31.0, 52.0, 69.0, 90.0);
/// The same lower edge in a window under 900 high.
pub const SHEET_LOW: f32 = 95.0;
/// How far the sheet reaches when it is unfolded to every table: wider, and up
/// to the signs of the three things, none of whose words it may cover.
pub const UNFOLDED: Area = Area::of(24.0, 50.5, 76.0, 97.0);
/// Nothing of ours stands above this, but for the cards in the deck box: the
/// guests of this picture sit there.
pub const ROOM_ENDS: f32 = 28.5;
/// Where the deck box's cards rise to, beside the group at the left.
pub const CARDS_RISE: f32 = 26.5;

const fn plate(area: Area, turn: f32) -> Carrier {
    Carrier {
        what: What::Name,
        area,
        tilt: Tilt {
            turn,
            along_x: 0.0,
            along_y: 0.0,
        },
        material: Material::Brass,
        size: 27.0,
        least: 13.0,
    }
}

impl Kind {
    /// The three, from left to right and in the order the Tab key walks them.
    pub const ALL: [Self; 3] = [Self::Table, Self::Draft, Self::House];

    /// Its rectangle for the pointer.
    #[must_use]
    pub const fn boxes(self) -> &'static [Area] {
        match self {
            Self::Table => const { &[Area::of(26.0, CARDS_RISE, 46.0, 47.5)] },
            Self::Draft => const { &[Area::of(49.6, ROOM_ENDS, 66.0, 47.5)] },
            Self::House => const { &[Area::of(70.0, ROOM_ENDS, 84.6, 49.4)] },
        }
    }

    /// Its brass plate.
    #[must_use]
    pub const fn carriers(self) -> &'static [Carrier] {
        match self {
            Self::Table => const { &[plate(Area::of(30.0, 39.2, 44.6, 45.2), -4.0)] },
            Self::Draft => const { &[plate(Area::of(52.0, 42.6, 64.0, 46.4), 0.5)] },
            Self::House => const { &[plate(Area::of(71.6, 42.6, 83.2, 47.6), 6.8)] },
        }
    }

    /// The light that falls on it while it is hot.
    #[must_use]
    pub const fn light(self) -> Ellipse {
        match self {
            Self::Table => Ellipse::of(35.5, 34.0, 19.0, 22.0),
            Self::Draft => Ellipse::of(57.6, 37.0, 19.0, 20.0),
            Self::House => Ellipse::of(78.0, 37.0, 15.0, 22.0),
        }
    }

    /// Its stop for the keys.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Table => "table",
            Self::Draft => "draft",
            Self::House => "house",
        }
    }

    /// The middle of its slip of paper: under its plate, on the table.
    #[must_use]
    pub const fn slip(self) -> (f32, f32) {
        match self {
            Self::Table => (37.6, 46.6),
            Self::Draft => (58.0, 47.4),
            Self::House => (77.4, 49.6),
        }
    }

    /// What its plate says.
    #[must_use]
    pub const fn name(self) -> Phrase {
        match self {
            Self::Table => Phrase::StepTable,
            Self::Draft => Phrase::StepDraft,
            Self::House => Phrase::StepHouse,
        }
    }

    /// The thing beside it, if the arrow leads to one.
    #[must_use]
    pub const fn beside(self, step: Step) -> Option<Self> {
        match (self, step) {
            (Self::Draft, Step::Left) => Some(Self::Table),
            (Self::Table, Step::Right) | (Self::House, Step::Left) => Some(Self::Draft),
            (Self::Draft, Step::Right) => Some(Self::House),
            _ => None,
        }
    }
}

/// A draft round that waits for players.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Round {
    /// What the packs are of.
    pub packs: String,
    /// Chairs taken.
    pub taken: usize,
    /// Chairs there are.
    pub chairs: usize,
}

/// What a line of the sheet leads to, by its place in its own list.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Leads {
    /// A table.
    Table(usize),
    /// A draft round.
    Draft(usize),
}

/// One line of the sheet of open tables.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Waiting {
    /// Where it leads.
    pub to: Leads,
    /// What the table is called.
    pub name: String,
    /// Its game, its chairs, and at most one more thing worth knowing.
    pub facts: String,
    /// Whether a password is asked for.
    pub locked: bool,
    /// Its type and its modes as pictures; a round of draft has none.
    pub marks: Option<play::Marks>,
}

/// The tables a newcomer can sit down at, in the listing's order: not one
/// that plays again and keeps its chairs, and not the player's own, whose way
/// back hangs on the top line.
fn open_to_all(games: &[GameSummary]) -> Vec<usize> {
    play::table_order(
        games,
        play::TableFilter::default(),
        play::TableSort::default(),
    )
    .into_iter()
    .filter(|i| {
        let game = &games[*i];
        game.joinable() && !game.rematch && !game.seated()
    })
    .collect()
}

/// How many lines the sheet has, which is also the number on the home's
/// folded card.
#[must_use]
pub fn count(games: &[GameSummary], rounds: &[Round]) -> usize {
    open_to_all(games).len() + rounds.len()
}

/// The lines of the sheet: friends' tables, then draft rounds, then the
/// fullest table first.
#[must_use]
pub fn waiting(
    games: &[GameSummary],
    rounds: &[Round],
    friend: impl Fn(&GameSummary) -> bool,
    lang: Lang,
) -> Vec<Waiting> {
    let taken = |g: &GameSummary| g.seats.iter().filter(|s| !s.open()).count();
    let open = |g: &GameSummary| g.seats.len() - taken(g);
    let mut tables = open_to_all(games);
    tables.sort_by_key(|i| (!friend(&games[*i]), open(&games[*i])));
    let of = |taken: usize, chairs: usize| {
        Phrase::StepSeats.fill(lang, &[&taken.to_string(), &chairs.to_string()])
    };
    let line = |i: usize| {
        let game = &games[i];
        let mut facts = Vec::new();
        if let Some(format) = play::table_format(game) {
            facts.push(shelf::format_label(lang, format));
        }
        let kind = play::Kind::of_game(game);
        if kind != play::Kind::FreeForAll {
            facts.push(kind.row().name.text(lang).into());
        }
        facts.push(of(taken(game), game.seats.len()));
        if friend(game) {
            facts.push(Phrase::StepFriend.text(lang).into());
        } else if game.locked {
            facts.push(Phrase::StepPassword.text(lang).into());
        }
        Waiting {
            to: Leads::Table(i),
            name: strips::table_name(game, lang),
            facts: facts.join(" · "),
            locked: game.locked,
            marks: Some(play::Marks::of(game)),
        }
    };
    let friends = tables.iter().filter(|i| friend(&games[**i])).count();
    let drafts = rounds.iter().enumerate().map(|(i, round)| Waiting {
        to: Leads::Draft(i),
        name: Phrase::StepRound.text(lang).into(),
        facts: [
            round.packs.clone(),
            of(round.taken, round.chairs),
            Phrase::StepWhenFull.text(lang).into(),
        ]
        .join(" · "),
        locked: false,
        marks: None,
    });
    let (near, others) = tables.split_at(friends);
    near.iter()
        .map(|i| line(*i))
        .chain(drafts)
        .chain(others.iter().map(|i| line(*i)))
        .collect()
}

#[cfg(test)]
mod tests;
