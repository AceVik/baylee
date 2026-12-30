//! The filter's words one press away: the kinds the list holds, a cost that
//! halves it, its colours, and what a player looks through a pile for.
//!
//! A chip is not a second filter. It writes its word into the search box
//! ([`crate::cardquery`]) and a second press takes the word out again, so what
//! is typed, what is pressed and what the builder sets are one text.

use super::{BrowseRow, Browser, FEW, Interaction, Names, PlayerView};
use crate::cardquery::{self, Key, Op, Query, Term, Value};
use crate::deckbuilder::Group as Kind;
use baylee_core::color::Color;
use baylee_core::types::TypeSet;

/// How many chips stand there before the rest is asked for.
const AT_FIRST: usize = 6;

/// How many of them a phone has room for.
const AT_FIRST_ON_A_PHONE: usize = 4;

/// The kinds a chip can name, with the word the search takes for each.
const KINDS: [(Kind, TypeSet, &str); 8] = [
    (Kind::Creature, TypeSet::CREATURE, "creature"),
    (Kind::Planeswalker, TypeSet::PLANESWALKER, "planeswalker"),
    (Kind::Instant, TypeSet::INSTANT, "instant"),
    (Kind::Sorcery, TypeSet::SORCERY, "sorcery"),
    (Kind::Artifact, TypeSet::ARTIFACT, "artifact"),
    (Kind::Enchantment, TypeSet::ENCHANTMENT, "enchantment"),
    (Kind::Battle, TypeSet::BATTLE, "battle"),
    (Kind::Land, TypeSet::LAND, "land"),
];

/// What one chip narrows the list to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Chip {
    /// Basic lands, or every card but those.
    Basic(bool),
    /// Cards that can be cast from where they lie.
    Castable,
    /// Cards that came since the pile was last looked at.
    Fresh,
    /// Cards of one kind.
    Kind(Kind),
    /// Cards that cost no more than this.
    Cost(u32),
    /// Cards already chosen.
    Taken,
    /// Cards of one colour, or of none.
    Colour(Option<Color>),
}

/// A chip as it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer {
    /// What it narrows the list to.
    pub chip: Chip,
    /// How many cards that is.
    pub cards: usize,
    /// Whether the filter says it now.
    pub on: bool,
}

/// The chips of a list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Chips {
    /// The ones that are drawn.
    pub drawn: Vec<Offer>,
    /// How many more there are.
    pub more: usize,
}

impl Chip {
    /// What it writes in the search box.
    #[must_use]
    pub fn word(self) -> String {
        match self {
            Self::Basic(true) => "is:basic".to_owned(),
            Self::Basic(false) => "-is:basic".to_owned(),
            Self::Castable => "is:castable".to_owned(),
            Self::Fresh => "is:new".to_owned(),
            Self::Taken => "is:taken".to_owned(),
            Self::Kind(kind) => {
                let word = KINDS.iter().find(|(it, ..)| *it == kind);
                format!("t:{}", word.map_or("card", |(_, _, word)| word))
            }
            Self::Cost(most) => format!("mv<={most}"),
            // `c:c` asks for no colour at least, which every card has.
            Self::Colour(None) => "c=c".to_owned(),
            Self::Colour(Some(colour)) => {
                format!("c:{}", colour.symbol().to_ascii_lowercase())
            }
        }
    }

    /// Whether `row` is one of the cards it leaves.
    fn holds(self, row: &BrowseRow) -> bool {
        match self {
            Self::Basic(basic) => row.marks.basic == basic,
            Self::Castable => row.marks.castable,
            Self::Fresh => row.marks.fresh,
            Self::Taken => row.standing.selected,
            Self::Kind(kind) => KINDS
                .iter()
                .any(|(it, types, _)| *it == kind && row.types.contains(*types)),
            Self::Cost(most) => row.mana_value <= most,
            Self::Colour(None) => row.colors.is_empty(),
            Self::Colour(Some(colour)) => row.colors.contains(colour),
        }
    }

    /// Whether `part` of a filter says something of the same sort, so that
    /// the chip joins it or takes its place.
    fn goes_with(self, part: &Query) -> bool {
        match self {
            Self::Kind(_) => one_of(part, KINDS.iter().map(|(kind, ..)| Self::Kind(*kind))),
            Self::Colour(_) => one_of(part, colours()),
            Self::Basic(_) => one_of(part, [true, false].into_iter().map(Self::Basic)),
            Self::Cost(_) => matches!(
                part,
                Query::Term(Term {
                    key: Key::ManaValue,
                    op: Op::Le,
                    value: Value::Number(_),
                })
            ),
            Self::Castable | Self::Fresh | Self::Taken => one_of(part, std::iter::once(self)),
        }
    }

    /// Whether two of its sort are asked for as "either of them". A card is
    /// seldom two kinds at once, and never below two costs.
    const fn adds_up(self) -> bool {
        matches!(self, Self::Kind(_) | Self::Colour(_))
    }

    /// The part of `parts` that speaks of what it does, and what that says.
    fn said_in(self, parts: &[Query]) -> Option<(usize, Vec<Query>)> {
        parts.iter().enumerate().find_map(|(at, part)| match part {
            Query::Any(any) if any.iter().all(|one| self.goes_with(one)) => Some((at, any.clone())),
            one if self.goes_with(one) => Some((at, vec![one.clone()])),
            _ => None,
        })
    }

    /// Whether a filter of `parts` asks for it.
    fn is_on(self, parts: &[Query]) -> bool {
        let own = cardquery::parse(&self.word());
        self.said_in(parts)
            .is_some_and(|(_, said)| said.contains(&own))
    }

    /// `text` with this chip's word put in, or taken out where it was there.
    fn pressed(self, text: &str) -> String {
        let mut parts = parts_of(text);
        let own = cardquery::parse(&self.word());
        let (at, mut said) = match self.said_in(&parts) {
            Some((at, said)) => {
                parts.remove(at);
                (at, said)
            }
            None => (parts.len(), Vec::new()),
        };
        if let Some(on) = said.iter().position(|one| *one == own) {
            said.remove(on);
        } else {
            if !self.adds_up() {
                said.clear();
            }
            said.push(own);
        }
        parts.insert(at, cardquery::any_of(said));
        cardquery::render(&cardquery::all_of(parts))
    }
}

/// Whether `part` is what one of `chips` writes.
fn one_of(part: &Query, mut chips: impl Iterator<Item = Chip>) -> bool {
    chips.any(|chip| cardquery::parse(&chip.word()) == *part)
}

/// Every colour's chip, and the one for none.
fn colours() -> impl Iterator<Item = Chip> {
    Color::ALL
        .into_iter()
        .map(Some)
        .chain([None])
        .map(Chip::Colour)
}

/// The conditions of a filter that all have to hold.
fn parts_of(text: &str) -> Vec<Query> {
    match cardquery::parse(text.trim()) {
        Query::Anything => Vec::new(),
        Query::All(parts) => parts,
        one => vec![one],
    }
}

/// The cost that parts `rows` most evenly.
fn halving(rows: &[&BrowseRow]) -> Option<u32> {
    let mut costs: Vec<u32> = rows.iter().map(|row| row.mana_value).collect();
    costs.sort_unstable();
    costs.dedup();
    let half = rows.len() / 2;
    let below = |most: u32| rows.iter().filter(|row| row.mana_value <= most).count();
    costs.into_iter().min_by_key(|cost| {
        let cards = below(*cost);
        // The dearest cost leaves every card and says nothing.
        (cards == rows.len(), cards.abs_diff(half))
    })
}

impl Browser {
    /// The chips over the list, counted over what the list holds with nothing
    /// typed. A list short enough to be read at a glance has none, and a chip
    /// that would leave all of it or nothing is not drawn, unless it is on.
    #[must_use]
    pub fn chips(
        &self,
        view: &PlayerView,
        interaction: Option<&Interaction>,
        names: Names<'_>,
        phone: bool,
    ) -> Chips {
        if interaction
            .is_some_and(|it| it.is_mine() && (it.is_ordering() || it.arrangement().is_some()))
        {
            return Chips::default();
        }
        let mut all = self.clone();
        all.search.field.clear();
        let rows = all.rows(view, interaction, names);
        // In a question it is counted what may be taken.
        let asked = rows.iter().any(|row| row.standing.selectable);
        let rows: Vec<&BrowseRow> = rows
            .iter()
            .filter(|row| !asked || row.standing.selectable)
            .collect();
        if rows.len() <= FEW {
            return Chips::default();
        }
        let parts = parts_of(self.filter());
        let offer = |chip: Chip| Offer {
            chip,
            cards: rows.iter().filter(|row| chip.holds(row)).count(),
            on: chip.is_on(&parts),
        };
        let mut kinds: Vec<Offer> = KINDS
            .iter()
            .map(|(kind, ..)| offer(Chip::Kind(*kind)))
            .collect();
        kinds.sort_by_key(|kind| std::cmp::Reverse(kind.cards));
        let lands = rows
            .iter()
            .filter(|row| row.types.contains(TypeSet::LAND))
            .count();
        // Which land it is is the question once most of them are lands.
        let mut chips: Vec<Offer> = [true, false]
            .into_iter()
            .filter(|_| lands * 2 > rows.len())
            .map(|basic| offer(Chip::Basic(basic)))
            .collect();
        chips.extend([Chip::Castable, Chip::Fresh].map(offer));
        chips.extend(kinds);
        chips.extend(halving(&rows).map(|most| offer(Chip::Cost(most))));
        chips.push(offer(Chip::Taken));
        chips.extend(colours().map(offer));
        chips.retain(|chip| chip.on || (chip.cards > 0 && chip.cards < rows.len()));
        let most = if self.every_chip {
            usize::MAX
        } else if phone {
            AT_FIRST_ON_A_PHONE
        } else {
            AT_FIRST
        };
        let mut more = 0;
        let mut room = most;
        chips.retain(|chip| {
            let drawn = room > 0 || chip.on;
            room = room.saturating_sub(1);
            more += usize::from(!drawn);
            drawn
        });
        Chips { drawn: chips, more }
    }

    /// Puts what `chip` says into the search box, or takes it out.
    pub fn press_chip(&mut self, chip: Chip) {
        let text = chip.pressed(self.filter());
        self.set_filter(text);
        self.spot = None;
        if self.typing {
            // The platform's own field is told the new text.
            self.typing_epoch += 1;
        }
    }

    /// Shows every chip, or the first of them again.
    pub const fn show_every_chip(&mut self) {
        self.every_chip = !self.every_chip;
    }

    /// Whether every chip is shown.
    #[must_use]
    pub const fn shows_every_chip(&self) -> bool {
        self.every_chip
    }
}
