//! What a deck of each shape must be: its size, how many copies of a card
//! it may hold, and for Commander its leaders and their colour identity.
//!
//! [`check`] is the shape alone, for a reader with no format to name: the
//! trained AI's deck generator. [`validate`] is the whole question, shape,
//! the format's verdicts and the chosen list, for the deck builder and the
//! gateway (`docs/banlists-and-formats.md`). Who may lead and which leaders
//! may pair is [`crate::decks::leader_of`] and
//! [`crate::decks::may_lead_together`], not a second copy of that rule.
//!
//! How many copies a deck may hold is asked per card, of [`copy_limit`]: a
//! shape has its number, a basic land has none, and a card that prints its
//! own ("A deck can have any number of cards named …") keeps to that in every
//! shape, the singleton ones included. Whoever counts copies asks there.

mod admitted;
mod deck_rules;
mod highlander;
mod rules;
#[cfg(test)]
mod rules_tests;
mod two_headed_giant;
mod words;

use std::collections::BTreeMap;

use baylee_cards_dsl::{CardDef, CopyLimit};
use baylee_core::color::ColorSet;
use baylee_core::ids::CardIndex;
use baylee_core::types::{SupertypeSet, TypeSet};

use crate::decks::{leader_of, may_lead_together};
use deck_rules::definitions;

pub use admitted::{DeckSize, admitted, same_format};
pub use baylee_cardtext::{ListRules, ListStatus, PoolFacts, Problem, Report, Standing, Unchecked};
pub use deck_rules::{circles_fit, limits_led_by, takes_any_identity};
pub use highlander::{
    EUROPEAN_BANS, EUROPEAN_BANS_SINCE, EUROPEAN_DEXTERITY, EUROPEAN_HIGHLANDER, EUROPEAN_POLICY,
    EUROPEAN_TRIALS, HIGHLANDER, canonical_format, card_legality, catalog_key, highlander_verdict,
};
pub use rules::{DeckCards, Rules, restricts_leading, validate, validate_loaded};
pub use two_headed_giant::two_headed_giant;
pub use words::{english_name, in_english};

/// A deck's shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// At least [`CONSTRUCTED_MIN`] cards, at most [`CONSTRUCTED_COPIES`] of
    /// any card with no other limit of its own ([`copy_limit`]).
    Constructed,
    /// Exactly [`SINGLETON_SIZE`] cards, one of each with no other limit of
    /// its own: Gladiator, and what the trained AI's deck generator makes.
    /// European Highlander takes more cards and no sideboard ([`limits_of`]).
    Highlander,
    /// One or two leaders that may lead together, and with them exactly
    /// [`SINGLETON_SIZE`] cards, one of each with no other limit of its own,
    /// every card within the leaders' colour identity.
    Commander,
}

/// The fewest cards a constructed deck holds; more is a deck too.
pub const CONSTRUCTED_MIN: usize = 60;
/// The most copies of one card a constructed deck holds, where neither the
/// card nor its being a basic land says otherwise ([`copy_limit`]).
pub const CONSTRUCTED_COPIES: usize = 4;
/// A singleton deck's size, leaders included.
pub const SINGLETON_SIZE: usize = 100;
/// The most cards a sideboard holds (CR 100.4a).
pub const SIDEBOARD_MAX: usize = 15;
/// The format of a deck that keeps to none, as the store spells it.
pub const FREEFORM: &str = "freeform";

/// The formats whose deck shape this build knows, by their stored key.
///
/// `brawl`, `standardbrawl`, `competitivebrawl`, `oathbreaker` and `tlr` are
/// not here on purpose. A Brawl deck may be led by a planeswalker (CR
/// 903.12c), Standard Brawl is sixty cards, and Oathbreaker has a signature
/// spell: asked as Commander they would refuse decks that are fine. Such a
/// format's verdicts are still read, and the report says the shape was not
/// asked ([`Unchecked::shape`]).
pub const SHAPES: &[(&str, Shape)] = &[
    ("alchemy", Shape::Constructed),
    ("commander", Shape::Commander),
    ("duel", Shape::Commander),
    ("future", Shape::Constructed),
    ("gladiator", Shape::Highlander),
    (HIGHLANDER, Shape::Highlander),
    ("historic", Shape::Constructed),
    ("legacy", Shape::Constructed),
    ("modern", Shape::Constructed),
    ("oldschool", Shape::Constructed),
    ("pauper", Shape::Constructed),
    ("paupercommander", Shape::Commander),
    ("penny", Shape::Constructed),
    ("pioneer", Shape::Constructed),
    ("predh", Shape::Commander),
    ("premodern", Shape::Constructed),
    ("standard", Shape::Constructed),
    ("timeless", Shape::Constructed),
    ("vintage", Shape::Constructed),
];

/// The shape family a format asks for. See [`limits_of`] for size differences
/// within a family. Returns `None` for one this build
/// does not know, [`FREEFORM`] included.
#[must_use]
pub fn shape_of(format: &str) -> Option<Shape> {
    let format = canonical_format(format);
    SHAPES
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(format))
        .map(|(_, shape)| *shape)
}

/// Deck construction limits for the format picker, library and validator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Main count, including commanders.
    pub main: usize,
    /// Maximum sideboard count.
    pub side: usize,
    /// Whether the main count is fixed. Otherwise it is a minimum.
    pub exact: bool,
}

impl Shape {
    /// How many copies the shape takes of a card that says nothing itself.
    const fn copies(self) -> usize {
        match self {
            Self::Constructed => CONSTRUCTED_COPIES,
            Self::Highlander | Self::Commander => 1,
        }
    }

    const fn limits(self) -> Limits {
        match self {
            Self::Constructed => Limits {
                main: CONSTRUCTED_MIN,
                side: SIDEBOARD_MAX,
                exact: false,
            },
            Self::Highlander => Limits {
                main: SINGLETON_SIZE,
                side: SIDEBOARD_MAX,
                exact: true,
            },
            Self::Commander => Limits {
                main: SINGLETON_SIZE,
                side: 0,
                exact: true,
            },
        }
    }

    fn limits_for(self, format: &str) -> Limits {
        if canonical_format(format) == HIGHLANDER {
            Limits {
                main: SINGLETON_SIZE,
                side: 0,
                exact: false,
            }
        } else {
            self.limits()
        }
    }
}

/// Size constraints for a named format, where known.
#[must_use]
pub fn limits_of(format: &str) -> Option<Limits> {
    shape_of(format).map(|shape| shape.limits_for(format))
}

/// How many copies a named format takes of a card with no other limit of its
/// own ([`copy_limit`]), where known.
#[must_use]
pub fn copies_of(format: &str) -> Option<usize> {
    shape_of(format).map(Shape::copies)
}

/// Whether `card` is a basic land, which every shape takes any number of.
#[must_use]
pub fn is_basic_land(card: CardIndex) -> bool {
    crate::by_index(card).is_some_and(is_basic)
}

fn is_basic(def: &CardDef) -> bool {
    let face = &def.faces[0];
    face.supertypes.contains(SupertypeSet::BASIC) && face.types.contains(TypeSet::LAND)
}

/// How many copies of `card` a deck of `shape` may hold, deck, sideboard and
/// leaders together, or `None` for any number.
///
/// A basic land has no limit. A card that prints its own keeps to that and
/// not to the shape's, in the singleton shapes too: its text overrides the
/// rule (CR 101.1). A format or a list that restricts the card to one copy is
/// another question, and [`validate`] still asks it.
#[must_use]
pub fn copy_limit(shape: Shape, card: CardIndex) -> Option<usize> {
    crate::by_index(card).map_or(Some(shape.copies()), |def| allowed(shape, def))
}

/// [`copy_limit`] of a definition in hand.
fn allowed(shape: Shape, def: &CardDef) -> Option<usize> {
    if is_basic(def) {
        return None;
    }
    match def.copies {
        CopyLimit::Format => Some(shape.copies()),
        CopyLimit::UpTo(printed) => Some(usize::from(printed)),
        CopyLimit::Any => None,
    }
}

/// A card's colour identity, as the registry records it (every face's).
#[must_use]
pub fn identity(card: CardIndex) -> Option<ColorSet> {
    crate::by_index(card).map(|def| def.color_identity)
}

/// Everything that keeps `main` (the library, leaders not in it) and
/// `leaders` from being a deck of `shape`; empty when it is one.
#[must_use]
pub fn check(shape: Shape, main: &[CardIndex], leaders: &[CardIndex]) -> Vec<Problem> {
    shape_problems(shape, main, &[], leaders)
}

/// A count as the wire writes it; no deck reaches `u32::MAX` cards.
fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// [`check`] with a sideboard. The copy limit runs over deck and sideboard
/// together (CR 100.4a), and a Commander deck has no sideboard (CR 903.5f).
pub(crate) fn shape_problems(
    shape: Shape,
    main: &[CardIndex],
    side: &[CardIndex],
    leaders: &[CardIndex],
) -> Vec<Problem> {
    shape_problems_at_size(shape, main, side, leaders, shape.limits())
}

/// Internal limited Commander builder: share every eligibility/copy/identity check.
pub(crate) fn commander_at_size(
    main: &[CardIndex],
    leaders: &[CardIndex],
    size: usize,
) -> Vec<Problem> {
    let limits = Limits {
        main: size,
        ..Shape::Commander.limits()
    };
    shape_problems_at_size(Shape::Commander, main, &[], leaders, limits)
}

fn shape_problems_at_size(
    shape: Shape,
    main: &[CardIndex],
    side: &[CardIndex],
    leaders: &[CardIndex],
    limits: Limits,
) -> Vec<Problem> {
    let limits = if shape == Shape::Commander {
        deck_rules::led_limits(limits, &definitions(leaders))
    } else {
        limits
    };
    let mut problems = Vec::new();
    for card in main.iter().chain(side).chain(leaders) {
        match crate::by_index(*card) {
            None => problems.push(Problem::UnknownCard { card: card.get() }),
            Some(def) if crate::is_plane(def) => {
                problems.push(Problem::NotLegal { card: card.get() });
            }
            Some(_) => {}
        }
    }
    let size = main.len() + leaders.len();
    let mut copies: BTreeMap<CardIndex, usize> = BTreeMap::new();
    for card in main.iter().chain(side).chain(leaders) {
        *copies.entry(*card).or_default() += 1;
    }
    problems.extend(too_many(&copies, |card| copy_limit(shape, card)));
    if limits.exact && size != limits.main {
        problems.push(Problem::WrongSize {
            have: count(size),
            need: count(limits.main),
        });
    } else if size < limits.main {
        problems.push(Problem::TooFew {
            have: count(size),
            need: count(limits.main),
        });
    }
    if side.len() > limits.side {
        problems.push(Problem::SideboardTooBig {
            have: count(side.len()),
            limit: count(limits.side),
        });
    }
    if shape != Shape::Commander {
        if !leaders.is_empty() {
            problems.push(Problem::LeadersNotTaken);
        }
        return problems;
    }
    leader_problems(main, leaders, &mut problems);
    problems
}

/// Every card of `copies` that is there more often than `limit` lets it.
fn too_many(
    copies: &BTreeMap<CardIndex, usize>,
    limit: impl Fn(CardIndex) -> Option<usize>,
) -> impl Iterator<Item = Problem> {
    copies.iter().filter_map(move |(&card, &have)| {
        let limit = limit(card).filter(|&limit| have > limit)?;
        Some(Problem::TooManyCopies {
            card: card.get(),
            have: count(have),
            limit: count(limit),
        })
    })
}

/// Who leads a Commander deck, and what they admit.
fn leader_problems(main: &[CardIndex], leaders: &[CardIndex], problems: &mut Vec<Problem>) {
    if leaders.is_empty() || leaders.len() > 2 {
        problems.push(Problem::Leaders {
            have: count(leaders.len()),
        });
    }
    let led: Vec<_> = leaders.iter().filter_map(|l| leader_of(*l)).collect();
    for l in &led {
        if !l.eligible() || (leaders.len() == 1 && !l.eligible_alone) {
            problems.push(Problem::NotALeader {
                card: l.index.get(),
            });
        }
    }
    if let [a, b] = led.as_slice()
        && a.eligible()
        && b.eligible()
        && !may_lead_together(a, b)
    {
        problems.push(Problem::CannotLeadTogether {
            card: a.index.get(),
            with: b.index.get(),
        });
    }
    // Without a leader there is no identity to keep to; the missing leader
    // is the problem, not every card that has a colour.
    let outside = if leaders.is_empty() {
        Vec::new()
    } else {
        deck_rules::outside_identity(&definitions(main), &definitions(leaders))
    };
    problems.extend(
        outside
            .into_iter()
            .map(|card| Problem::OutsideIdentity { card: card.get() }),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(name: &str) -> CardIndex {
        crate::decks::by_name(name).unwrap_or_else(|| panic!("{name} is in the pool"))
    }

    fn many(name: &str, n: usize) -> Vec<CardIndex> {
        vec![card(name); n]
    }

    /// A card's printed number stands in every shape, above and below the
    /// shape's own. No card of the pool prints one yet, so this one is made
    /// up.
    #[test]
    fn a_card_that_prints_its_own_number_keeps_to_that() {
        let plain = crate::by_index(card("Counterspell")).unwrap();
        let printing = |copies| CardDef { copies, ..*plain };
        for (shape, own) in [
            (Shape::Constructed, 4),
            (Shape::Highlander, 1),
            (Shape::Commander, 1),
        ] {
            assert_eq!(allowed(shape, &printing(CopyLimit::Format)), Some(own));
            assert_eq!(allowed(shape, &printing(CopyLimit::UpTo(7))), Some(7));
            assert_eq!(allowed(shape, &printing(CopyLimit::Any)), None);
        }

        let (seven, any) = (CardIndex::new(1), CardIndex::new(2));
        let limit = |card| {
            allowed(
                Shape::Commander,
                &printing(if card == any {
                    CopyLimit::Any
                } else {
                    CopyLimit::UpTo(7)
                }),
            )
        };
        let problems =
            |have| too_many(&BTreeMap::from([(seven, have), (any, 90)]), limit).collect::<Vec<_>>();
        assert_eq!(problems(7), []);
        assert_eq!(
            problems(8),
            [Problem::TooManyCopies {
                card: seven.get(),
                have: 8,
                limit: 7,
            }]
        );
    }

    /// The question every other counter of copies asks.
    #[test]
    fn a_shape_has_a_number_and_a_basic_land_has_none() {
        assert_eq!(
            copy_limit(Shape::Constructed, card("Counterspell")),
            Some(4)
        );
        assert_eq!(copy_limit(Shape::Highlander, card("Counterspell")), Some(1));
        assert_eq!(copy_limit(Shape::Commander, card("Sol Ring")), Some(1));
        assert_eq!(copy_limit(Shape::Commander, card("Island")), None);
        assert_eq!(
            copy_limit(Shape::Constructed, CardIndex::new(u32::MAX)),
            Some(4)
        );
    }

    #[test]
    fn a_constructed_deck_takes_four_copies_and_any_number_of_basics() {
        let mut deck = many("Island", 52);
        deck.extend(many("Counterspell", 4));
        deck.extend(many("Sol Ring", 4));
        assert_eq!(check(Shape::Constructed, &deck, &[]), []);
        deck.push(card("Sol Ring"));
        assert_eq!(
            check(Shape::Constructed, &deck, &[]),
            [Problem::TooManyCopies {
                card: card("Sol Ring").get(),
                have: 5,
                limit: 4
            }]
        );
        // More than sixty is a deck; fewer is not.
        let short = many("Island", 59);
        assert_eq!(
            check(Shape::Constructed, &short, &[]),
            [Problem::TooFew { have: 59, need: 60 }]
        );
        assert_eq!(check(Shape::Constructed, &many("Island", 75), &[]), []);
    }

    #[test]
    fn a_highlander_deck_is_a_hundred_singletons_and_basics() {
        let mut deck = many("Plains", 98);
        deck.push(card("Sol Ring"));
        deck.push(card("Swords to Plowshares"));
        assert_eq!(check(Shape::Highlander, &deck, &[]), []);
        deck[0] = card("Sol Ring");
        assert!(
            check(Shape::Highlander, &deck, &[]).contains(&Problem::TooManyCopies {
                card: card("Sol Ring").get(),
                have: 2,
                limit: 1
            })
        );
        assert_eq!(
            check(Shape::Highlander, &deck[..99], &[]),
            [
                Problem::TooManyCopies {
                    card: card("Sol Ring").get(),
                    have: 2,
                    limit: 1
                },
                Problem::WrongSize {
                    have: 99,
                    need: 100
                }
            ]
        );
    }

    /// Every card within the leader's identity, the leader counted among
    /// the hundred, a second leader only when the two may lead together.
    #[test]
    fn a_commander_deck_keeps_to_its_leaders() {
        let tazri = card("General Tazri");
        let mut deck = many("Island", 97);
        deck.push(card("Sol Ring"));
        deck.push(card("Swords to Plowshares"));
        assert_eq!(check(Shape::Commander, &deck, &[tazri]), []);
        assert_eq!(
            check(Shape::Commander, &deck, &[]),
            [
                Problem::WrongSize {
                    have: 99,
                    need: 100
                },
                Problem::Leaders { have: 0 }
            ]
        );
        // A mono-white leader cannot take an Island.
        let white = crate::all()
            .find(|d| {
                crate::decks::leader_of(d.index).is_some_and(|l| l.eligible_alone)
                    && d.color_identity == ColorSet::from_slice(&[baylee_core::color::Color::White])
            })
            .expect("a mono-white leader in the pool")
            .index;
        assert!(
            check(Shape::Commander, &deck, &[white]).contains(&Problem::OutsideIdentity {
                card: card("Island").get()
            })
        );
        // Two leaders that are not partners.
        let problems = check(Shape::Commander, &deck[1..], &[tazri, white]);
        assert!(
            problems.contains(&Problem::CannotLeadTogether {
                card: tazri.get(),
                with: white.get()
            }),
            "{problems:?}"
        );
        // A card that may not lead.
        assert!(
            check(Shape::Commander, &deck, &[card("Sol Ring")]).contains(&Problem::NotALeader {
                card: card("Sol Ring").get()
            })
        );
    }

    #[test]
    fn only_commander_takes_leaders() {
        let deck = many("Island", 99);
        assert!(
            check(Shape::Highlander, &deck, &[card("General Tazri")])
                .contains(&Problem::LeadersNotTaken)
        );
    }

    #[test]
    fn a_format_names_its_shape_and_one_not_known_names_none() {
        assert_eq!(shape_of("modern"), Some(Shape::Constructed));
        assert_eq!(shape_of("Commander"), Some(Shape::Commander));
        assert_eq!(shape_of("gladiator"), Some(Shape::Highlander));
        assert_eq!(shape_of("brawl"), None, "a planeswalker may lead it");
        assert_eq!(shape_of("oathbreaker"), None);
        assert_eq!(shape_of(FREEFORM), None);
    }
}
