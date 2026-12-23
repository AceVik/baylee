//! "Choose one or more", asked the way the card asks it: the player ticks
//! the modes they want and casts once.
//!
//! # Why this exists
//!
//! The engine offers a spell that chooses more than one mode (CR 700.2a) as
//! one option per **set** of modes, `CastModeKind::Modes(mask)`, each at the
//! price of that set: Farewell's four modes are fifteen options. Drawn one
//! row per option, that is fifteen rows that all cost `{4}{W}{W}`, a sheet
//! that has room for nine of them, and a first row (artifacts alone) that a
//! player who meant "creatures and enchantments" casts by pressing the key
//! the sheet suggested (report 01a27b3fc058, 15.12.2026).
//!
//! So the sheet draws one row per **mode**, by its printed words, with a
//! box to tick, and one row that casts what is ticked. This module is the
//! arithmetic between the two: which offered option a set of ticks is, and
//! which mode may be ticked next. It reads nothing but the engine's offer,
//! which is what keeps it honest:
//!
//! - "choose two" (Cryptic Command) is offered as the six pairs and nothing
//!   else, so a third tick is refused because no offer holds three modes;
//! - a mode whose targets the board lacks is in no offered set, so it cannot
//!   be ticked at all;
//! - a spree set the mana does not reach is not offered, so the mode that
//!   would make it unaffordable cannot be added to what is ticked.
//!
//! None of it needs the card's own "choose N": the offer already is that
//! rule, applied to this board.
//!
//! A triggered ability that chooses several modes is asked the same way
//! (CR 603.3c), its sets offered at no price. "Choose up to one" and "you
//! may choose two" offer the empty set beside them, which nothing ticked
//! answers.
//!
//! `RepeatedModes` (a mode chosen more than once, CR 700.2d) is a count per
//! mode rather than a tick, and stays one row per option.

use baylee_engine::choice::{CastModeDesc, CastModeKind};

/// The index a tick row's button answers with: [`MODE_TICK`] `+ mode`, for
/// the eight modes a mask can name.
///
/// Out of the way of every row index and of the other sentinels a chooser
/// row carries (`targeting::NEXT`, `interaction::UNDO`, `piles::TOGGLE`, the
/// attack list's fold).
pub const MODE_TICK: usize = usize::MAX - 420;

/// The index the row that casts what is ticked answers with.
pub const MODE_CAST: usize = usize::MAX - 410;

// The sentinels stand clear of each other and of the other chooser
// sentinels' run, which starts at `interaction::UNDO` and counts up.
const _: () = assert!(MODE_TICK + 8 <= MODE_CAST && MODE_CAST < crate::interaction::UNDO);

/// The mode a tick row's index names, if it is one.
#[must_use]
pub fn tick_of(index: usize) -> Option<usize> {
    index
        .checked_sub(MODE_TICK)
        .filter(|mode| *mode < u8::BITS as usize)
}

/// The sets of modes an offer holds, each with the option that is it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModeSets {
    /// `(mask, option index)`, in the offer's order.
    offered: Vec<(u8, usize)>,
    /// The option that chooses no mode at all, if it is offered.
    none: Option<usize>,
}

impl ModeSets {
    /// The sets among `options`, or `None` when no option is a set of modes:
    /// such a chooser stays a list of rows. So does a "choose one" offered
    /// beside a set, which is entwine (CR 702.42a: one mode, or all of them
    /// for the entwine cost): its modes are not ticked, and its rows say so.
    ///
    /// Beside several sets it is the kicker that allows more than one mode
    /// (*Inscription of Ruin*). Those are ticked: one tick is the spell as
    /// printed, the first option that is that set, and two are the kicked one.
    #[must_use]
    pub fn of(options: impl IntoIterator<Item = (usize, CastModeKind)>) -> Option<Self> {
        let options: Vec<(usize, CastModeKind)> = options.into_iter().collect();
        let one = |kind: &CastModeKind| matches!(kind, CastModeKind::Mode(_));
        let sets = |kind: &CastModeKind| matches!(kind, CastModeKind::Modes(_));
        if options.iter().any(|(_, kind)| one(kind))
            && options.iter().filter(|(_, kind)| sets(kind)).count() < 2
        {
            return None;
        }
        let none = options
            .iter()
            .find(|(_, kind)| *kind == CastModeKind::Modes(0))
            .map(|(at, _)| *at);
        let offered: Vec<(u8, usize)> = options
            .into_iter()
            .filter_map(|(at, kind)| match kind {
                CastModeKind::Modes(set) => Some((set, at)),
                CastModeKind::Mode(mode) => bit(mode).map(|set| (set, at)),
                _ => None,
            })
            .collect();
        (!offered.is_empty()).then_some(Self { offered, none })
    }

    /// The same, read off a `Prompt::CastMode`'s options.
    #[must_use]
    pub fn of_options(options: &[CastModeDesc]) -> Option<Self> {
        Self::of(
            options
                .iter()
                .enumerate()
                .map(|(at, option)| (at, option.kind)),
        )
    }

    /// Every mode that is in at least one offered set: the modes a player
    /// can tick at all.
    #[must_use]
    pub fn reach(&self) -> u8 {
        self.offered.iter().fold(0, |all, (set, _)| all | set)
    }

    /// The option the ticked set is, if the engine offered exactly that set.
    #[must_use]
    pub fn answer(&self, ticked: u8) -> Option<usize> {
        self.offered
            .iter()
            .find(|(set, _)| *set == ticked)
            .map(|(_, at)| *at)
            .or(self.none.filter(|_| ticked == 0))
    }

    /// Whether `mode` may be added to `ticked`: some offered set holds both.
    #[must_use]
    pub fn may_tick(&self, ticked: u8, mode: usize) -> bool {
        let Some(bit) = bit(mode) else {
            return false;
        };
        let want = ticked | bit;
        self.offered.iter().any(|(set, _)| set & want == want)
    }

    /// `ticked` with `mode` turned over. A tick always comes off; one goes on
    /// only where [`Self::may_tick`] allows it, and otherwise nothing changes.
    #[must_use]
    pub fn toggle(&self, ticked: u8, mode: usize) -> u8 {
        let Some(bit) = bit(mode) else {
            return ticked;
        };
        if ticked & bit != 0 {
            ticked & !bit
        } else if self.may_tick(ticked, mode) {
            ticked | bit
        } else {
            ticked
        }
    }

    /// What is ticked before the player has ticked anything: nothing, unless
    /// the offer is one set, which is then the only answer there is.
    #[must_use]
    pub fn start(&self) -> u8 {
        match self.offered.as_slice() {
            [(set, _)] if self.none.is_none() => *set,
            _ => 0,
        }
    }

    /// `ticked` as it still stands against this offer: the ticks it held
    /// while they still lie inside one offered set, else where it starts.
    /// An offer that shrank under a standing sheet (a target left the
    /// table) takes its ticks back rather than keeping a set nothing casts.
    #[must_use]
    pub fn keep(&self, ticked: u8) -> u8 {
        if ticked != 0 && self.offered.iter().any(|(set, _)| set & ticked == ticked) {
            ticked
        } else {
            self.start()
        }
    }
}

/// The bit for `mode`, for the eight a mask can hold.
fn bit(mode: usize) -> Option<u8> {
    u32::try_from(mode)
        .ok()
        .and_then(|mode| 1_u8.checked_shl(mode))
}

/// What a standing chooser has ticked, and where its cursor is.
///
/// Held by the table for the one card whose chooser is standing; a chooser
/// about another card starts afresh ([`Self::for_card`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ticks {
    /// The card the chooser is about.
    pub card: Option<baylee_core::ids::ObjectId>,
    /// The ticked modes, bit `i` for mode `i`.
    pub set: u8,
    /// The row the keyboard stands on.
    pub cursor: usize,
}

impl Ticks {
    /// The ticks and cursor for `card`'s chooser against `sets`: what was
    /// ticked while they still fit the offer, else a fresh start, its cursor
    /// on the first mode that can be ticked at all (tick row `i` is mode
    /// `i`): Three Steps Ahead with nothing on the stack stood the cursor on
    /// its counter, which no key could tick.
    #[must_use]
    pub fn for_card(self, card: baylee_core::ids::ObjectId, sets: &ModeSets) -> Self {
        if self.card == Some(card) {
            Self {
                set: sets.keep(self.set),
                ..self
            }
        } else {
            Self {
                card: Some(card),
                set: sets.start(),
                cursor: usize::try_from(sets.reach().trailing_zeros()).unwrap_or(0),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_core::generated::index;
    use baylee_core::mana::ManaCost;

    /// The engine's own offer for a card: one option per set
    /// `casting::mode_sets` lists, at the printed price, the way
    /// `cast_options` builds it.
    fn offer(card: baylee_core::ids::CardIndex) -> (Vec<CastModeDesc>, usize) {
        let def = baylee_cards::by_index(card).expect("the card is in the pool");
        let (modes, choose, _) = def
            .abilities_for_face(0)
            .iter()
            .find_map(baylee_cards_dsl::AbilityDef::modal_spell)
            .expect("a modal spell");
        let options = baylee_engine::casting::mode_sets(modes, choose)
            .enumerate()
            .map(|(at, set)| CastModeDesc {
                index: u32::try_from(at).expect("few"),
                kind: CastModeKind::Modes(set),
                cost: ManaCost::ZERO,
            })
            .collect();
        (options, modes.len())
    }

    /// Every subset of Farewell's four modes is the one option that names
    /// it, and the empty set is none: fifteen ticked sets, fifteen answers,
    /// each the option whose mask is exactly what was ticked.
    #[test]
    fn every_set_of_farewell_s_four_modes_is_the_option_that_names_it() {
        let (options, modes) = offer(index::FAREWELL);
        assert_eq!(modes, 4);
        assert_eq!(options.len(), 15, "one or more of four");
        let sets = ModeSets::of_options(&options).expect("sets of modes");
        assert_eq!(sets.reach(), 0b1111);
        assert_eq!(sets.answer(0), None, "nothing ticked casts nothing");
        for ticked in 1_u8..16 {
            let at = sets.answer(ticked).expect("every non-empty set is offered");
            assert_eq!(options[at].kind, CastModeKind::Modes(ticked));
            for mode in 0..4 {
                assert!(sets.may_tick(ticked, mode), "one or more: no cap");
            }
        }
        assert_eq!(sets.start(), 0, "fifteen ways: the player ticks");
    }

    /// The ticks a player makes, one press at a time, reach the set they
    /// mean: creatures, then enchantments, then creatures off again.
    #[test]
    fn ticking_and_unticking_reaches_the_set_a_player_means() {
        let (options, _) = offer(index::FAREWELL);
        let sets = ModeSets::of_options(&options).expect("sets of modes");
        let mut ticked = sets.start();
        ticked = sets.toggle(ticked, 1);
        ticked = sets.toggle(ticked, 2);
        assert_eq!(ticked, 0b0110);
        let at = sets.answer(ticked).expect("creatures and enchantments");
        assert_eq!(options[at].kind, CastModeKind::Modes(0b0110));
        ticked = sets.toggle(ticked, 1);
        assert_eq!(ticked, 0b0100, "a tick always comes off");
        assert_eq!(sets.toggle(ticked, 9), ticked, "no ninth mode");
    }

    /// "Choose two": the six pairs and nothing else. One tick casts
    /// nothing, two cast their pair, and a third is refused because no
    /// offer holds three — the cap is the offer's, not the card's.
    #[test]
    fn choose_two_casts_a_pair_and_refuses_a_third_tick() {
        let (options, modes) = offer(index::CRYPTIC_COMMAND);
        assert_eq!(modes, 4);
        assert_eq!(options.len(), 6, "the pairs of four");
        let sets = ModeSets::of_options(&options).expect("sets of modes");
        for ticked in 1_u8..16 {
            let pair = ticked.count_ones() == 2;
            assert_eq!(sets.answer(ticked).is_some(), pair, "{ticked:04b}");
            if pair {
                for mode in 0..4 {
                    let on = ticked & (1 << mode) != 0;
                    assert_eq!(sets.may_tick(ticked, mode), on, "{ticked:04b} +{mode}");
                    if !on {
                        assert_eq!(sets.toggle(ticked, mode), ticked, "a third is refused");
                    }
                }
            }
        }
        let one = sets.toggle(sets.start(), 0);
        assert_eq!(one, 0b0001);
        assert_eq!(sets.answer(one), None, "one of two casts nothing yet");
        assert!(sets.may_tick(one, 3));
    }

    /// A mode the board leaves out (no legal target) is in no offered set:
    /// it cannot be ticked, and the ticks around it still reach their sets.
    #[test]
    fn a_mode_in_no_offered_set_cannot_be_ticked() {
        let options: Vec<CastModeDesc> = (1_u8..16)
            .filter(|set| set & 0b0010 == 0)
            .enumerate()
            .map(|(at, set)| CastModeDesc {
                index: u32::try_from(at).expect("few"),
                kind: CastModeKind::Modes(set),
                cost: ManaCost::ZERO,
            })
            .collect();
        let sets = ModeSets::of_options(&options).expect("sets of modes");
        assert_eq!(sets.reach(), 0b1101);
        assert!(!sets.may_tick(0, 1));
        assert_eq!(sets.toggle(0b0001, 1), 0b0001);
        assert_eq!(
            options[sets.answer(0b1001).expect("offered")].kind,
            CastModeKind::Modes(0b1001)
        );
        assert_eq!(
            sets.keep(0b0011),
            0,
            "a set that left the offer starts over"
        );
        assert_eq!(sets.keep(0b0101), 0b0101);
    }

    /// "Choose up to two": nothing ticked is an answer of its own, and no
    /// more than two are ticked. Where the board leaves only that answer, it
    /// is the one the sheet starts with.
    #[test]
    fn choose_up_to_two_casts_with_nothing_ticked() {
        let set = |set| CastModeKind::Modes(set);
        let sets = ModeSets::of([(0, set(0)), (1, set(0b01)), (2, set(0b10)), (3, set(0b11))])
            .expect("sets of modes");
        assert_eq!(sets.start(), 0);
        assert_eq!(sets.answer(0), Some(0));
        assert_eq!(sets.answer(sets.toggle(0, 1)), Some(2));
        assert_eq!(sets.answer(0b11), Some(3));
        let none = ModeSets::of([(0, set(0))]).expect("the empty set");
        assert_eq!(none.answer(none.start()), Some(0));
        assert!(!none.may_tick(0, 0));
    }

    /// The answer is the option's position among *all* the options, so a
    /// set offered beside other ways (a suspend row, an alternative cost)
    /// answers with its own index and not its place among the sets.
    #[test]
    fn a_set_answers_with_its_place_among_every_option() {
        let options = [
            (0, CastModeKind::Normal),
            (1, CastModeKind::Modes(0b01)),
            (2, CastModeKind::Alternative(0)),
            (3, CastModeKind::Modes(0b11)),
        ];
        let sets = ModeSets::of(options).expect("sets of modes");
        assert_eq!(sets.answer(0b11), Some(3));
        assert_eq!(sets.answer(0b01), Some(1));
        assert_eq!(sets.answer(0b10), None);
        assert!(ModeSets::of([(0, CastModeKind::Mode(1))]).is_none());
        // Entwine: each mode alone, or all of them for the entwine cost. A
        // "choose one" beside a set is no ticking chooser.
        assert!(
            ModeSets::of([
                (0, CastModeKind::Mode(0)),
                (1, CastModeKind::Mode(1)),
                (2, CastModeKind::Modes(0b11)),
            ])
            .is_none()
        );
    }

    /// "Choose up to one" of a triggered ability: nothing ticked is the
    /// answer that chooses none, and a lone set is no longer the only one.
    #[test]
    fn nothing_ticked_answers_where_no_mode_is_offered_as_a_choice() {
        let sets = ModeSets::of([
            (0, CastModeKind::Modes(0)),
            (1, CastModeKind::Modes(0b01)),
            (2, CastModeKind::Modes(0b10)),
        ])
        .expect("sets of modes");
        assert_eq!((sets.start(), sets.answer(0)), (0, Some(0)));
        assert_eq!(sets.answer(0b10), Some(2));
        assert_eq!(sets.reach(), 0b11);
        assert!(!sets.may_tick(0b01, 1), "up to one");
        let both = ModeSets::of([(0, CastModeKind::Modes(0)), (1, CastModeKind::Modes(0b11))])
            .expect("both or none");
        assert_eq!((both.start(), both.answer(0)), (0, Some(0)));
        assert_eq!(both.answer(0b01), None, "one of the two is no answer");
        assert!(ModeSets::of([(0, CastModeKind::Modes(0))]).is_none());
    }

    /// One offered set is the only answer, so it stands ticked from the
    /// start; and the ticks belong to their card.
    #[test]
    fn one_offered_set_starts_ticked_and_ticks_belong_to_their_card() {
        let sets = ModeSets::of([(0, CastModeKind::Modes(0b100))]).expect("one set");
        assert_eq!(sets.start(), 0b100);
        let a = baylee_core::ids::ObjectId::new(7, 0);
        let b = baylee_core::ids::ObjectId::new(8, 0);
        let ticks = Ticks {
            card: Some(a),
            set: 0b100,
            cursor: 2,
        };
        assert_eq!(ticks.for_card(a, &sets), ticks);
        let fresh = ticks.for_card(b, &sets);
        assert_eq!(
            (fresh.card, fresh.set, fresh.cursor),
            (Some(b), 0b100, 2),
            "a fresh chooser stands on the first mode it can tick"
        );
    }

    #[test]
    fn the_sentinels_name_eight_modes_and_nothing_else() {
        assert_eq!(tick_of(MODE_TICK), Some(0));
        assert_eq!(tick_of(MODE_TICK + 7), Some(7));
        assert_eq!(tick_of(MODE_TICK + 8), None);
        assert_eq!(tick_of(MODE_CAST), None);
        assert_eq!(tick_of(3), None);
    }

    /// One mode at the printed price, or any number of them kicked: the ticks
    /// find the cheaper option for one, and the kicked one for two.
    #[test]
    fn one_tick_is_the_unkicked_spell() {
        let mut offer: Vec<(usize, CastModeKind)> = (0..3)
            .map(|mode| (mode, CastModeKind::Mode(mode)))
            .collect();
        offer.extend((0..8_u8).map(|set| (3 + usize::from(set), CastModeKind::Modes(set))));
        let sets = ModeSets::of(offer).expect("ticked");
        assert_eq!(sets.answer(0b010), Some(1));
        assert_eq!(sets.answer(0b011), Some(3 + 0b011));
        assert_eq!(sets.answer(0b111), Some(3 + 0b111));
    }
}
