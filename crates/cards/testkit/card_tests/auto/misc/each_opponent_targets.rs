//! "For each opponent, … up to one target … that player controls" on a spell
//! and on a loyalty ability, played: one question for each opponent, each for
//! one permanent of that player (CR 601.2c, 115.1).
//!
//! Below rules revision 6 a spell and a loyalty ability asked one question for
//! all opponents at once and took any number, so in a duel Mass Mutiny took
//! every creature of the one opponent. The cards' definitions are the same at
//! both; the engine asks differently (`eval::asks_player_by_player`).

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use lk::{P0, P1};

/// The last revision that asks once for all, and the first that asks one
/// opponent after another.
const BEFORE: u16 = 5;
const FIXED: u16 = 6;

type Game = Engine<RegistryLookup>;

/// How a card reaches its question.
#[derive(Clone, Copy)]
enum Play {
    /// Cast from hand with this mana floating.
    Cast(&'static [(ManaColor, u32)]),
    /// The ability with this index of a permanent on the battlefield.
    Activate(u32),
}

/// One card in a duel against `theirs`, two permanents it may target, and
/// `other`, one it may not.
struct Duelled {
    card: CardIndex,
    play: Play,
    theirs: [CardIndex; 2],
    other: CardIndex,
    /// Whether the card did to the permanent what it says.
    happened: fn(&Game, ObjectId) -> bool,
}

impl Duelled {
    /// The game at its target question, with the two permanents.
    #[track_caller]
    fn asked(&self, revision: u16) -> (Game, [ObjectId; 2]) {
        let mut board = vec![index::SERRA_ANGEL];
        let mut hand = vec![];
        match self.play {
            Play::Cast(_) => hand.push(self.card),
            Play::Activate(_) => board.push(self.card),
        }
        let [first, second] = self.theirs;
        let mut e = lk::game_at(
            revision,
            SEED,
            &board,
            &[first, second, self.other],
            &hand,
            &[],
        );
        match self.play {
            Play::Cast(mana) => {
                lk::float(&mut e, P0, mana);
                cast_with_floating(&mut e, P0, self.card);
            }
            Play::Activate(ability) => activate(&mut e, P0, self.card, ability),
        }
        let theirs = self.theirs.map(|card| lk::obj(&e, P1, card));
        let Pending::ChooseTargets {
            player, options, ..
        } = e.pending().clone()
        else {
            panic!("a target question, got {:?}", e.pending())
        };
        assert_eq!(player, P0);
        let mut offered = options;
        offered.sort_unstable();
        let mut expected = theirs.to_vec();
        expected.sort_unstable();
        assert_eq!(offered, expected, "the opponent's two and nothing else");
        (e, theirs)
    }

    /// At revision 6 the one opponent loses one permanent or none, below it
    /// both.
    #[track_caller]
    fn takes_one_of_the_one_opponent(&self) {
        let (mut e, [first, second]) = self.asked(FIXED);
        let Pending::ChooseTargets { min, max, .. } = *e.pending() else {
            unreachable!()
        };
        assert_eq!((min, max), (0, 1), "\"up to one\"");
        let both = PlayerAction::ChooseTargets {
            objects: vec![first, second],
            players: vec![],
        };
        assert!(e.apply(P0, both).is_err(), "two of one opponent");
        lk::aim(&mut e, &[second], &[]);
        lk::settle(&mut e);
        assert!((self.happened)(&e, second));
        assert!(!(self.happened)(&e, first));

        let (mut e, theirs) = self.asked(FIXED);
        lk::aim(&mut e, &[], &[]);
        lk::settle(&mut e);
        assert!(!theirs.iter().any(|&id| (self.happened)(&e, id)));

        let (mut e, theirs) = self.asked(BEFORE);
        lk::aim(&mut e, &theirs, &[]);
        lk::settle(&mut e);
        assert!(
            theirs.iter().all(|&id| (self.happened)(&e, id)),
            "a recorded game keeps its answer"
        );
    }
}

fn taken(e: &Game, id: ObjectId) -> bool {
    e.state().object(id).is_some_and(|o| o.controller == P0)
}

fn dead(e: &Game, id: ObjectId) -> bool {
    lk::zone_of(e, id) == Zone::Graveyard
}

fn returned(e: &Game, id: ObjectId) -> bool {
    lk::zone_of(e, id) == Zone::Hand
}

/// Player 0 has a token as big as the creature: the test's creatures differ
/// in size.
fn copied(e: &Game, id: ObjectId) -> bool {
    e.state().battlefield_seen().any(|token| {
        e.state()
            .object(token)
            .is_some_and(|o| o.card.is_none() && o.controller == P0)
            && pt(e, token) == pt(e, id)
    })
}

/// "For each opponent, gain control of up to one target creature that player
/// controls until end of turn. Untap those creatures. They gain haste until end
/// of turn."
#[test]
fn mass_mutiny_takes_one_creature_in_a_duel_not_all() {
    let duel = Duelled {
        card: card_index("d96763a0-6a6e-4520-899a-468b4bb307c8"),
        play: Play::Cast(&[(ManaColor::Red, 5)]),
        theirs: [index::GRIZZLY_BEARS, index::HILL_GIANT],
        other: index::SOL_RING,
        happened: |e, id| {
            taken(e, id) && !lk::tapped(e, id) && keywords(e, id).contains(KeywordSet::HASTE)
        },
    };
    duel.takes_one_of_the_one_opponent();

    // "Until end of turn", and the tapped creature untaps.
    let (mut e, [_, giant]) = duel.asked(FIXED);
    e.dev_state_mut(P0).unwrap().set_tapped(giant, true);
    lk::aim(&mut e, &[giant], &[]);
    lk::settle(&mut e);
    assert!(taken(&e, giant) && !lk::tapped(&e, giant));
    reach_their_main_phase(&mut e, P1);
    assert!(!taken(&e, giant));
}

/// "For each opponent, gain control of up to one target creature or
/// planeswalker that player controls with mana value 3 or less."
#[test]
fn tempted_by_the_oriq_takes_one_permanent_of_an_opponent() {
    Duelled {
        card: card_index("304450b0-bde6-4d69-bcaf-fb9b9bae2e4b"),
        play: Play::Cast(&[(ManaColor::Blue, 4)]),
        theirs: [index::GRIZZLY_BEARS, index::JACE_BELEREN],
        other: index::HILL_GIANT,
        happened: taken,
    }
    .takes_one_of_the_one_opponent();
}

/// "For each opponent, choose up to one target creature that player controls.
/// Mega Flare deals damage equal to the greatest power among creatures you
/// control to each of the chosen creatures." Player 0 has a creature with power
/// 4.
#[test]
fn mega_flare_burns_one_creature_of_an_opponent() {
    Duelled {
        card: card_index("891c6ca5-d238-4ac2-8df4-c6dc9a807562"),
        play: Play::Cast(&[(ManaColor::Red, 3)]),
        theirs: [index::GRIZZLY_BEARS, index::HILL_GIANT],
        other: index::SOL_RING,
        happened: dead,
    }
    .takes_one_of_the_one_opponent();
}

/// "If this spell was kicked, create a 6/6 red Dragon creature token with
/// flying." The Dragon is there before the damage is counted.
#[test]
fn a_kicked_mega_flare_counts_its_own_dragon() {
    let mega_flare = card_index("891c6ca5-d238-4ac2-8df4-c6dc9a807562");
    let mut e = lk::game_at(FIXED, SEED, &[], &[index::CRAW_WURM], &[mega_flare], &[]);
    let wurm = lk::obj(&e, P1, index::CRAW_WURM);
    lk::float(&mut e, P0, &[(ManaColor::Red, 8)]);
    cast_with_floating(&mut e, P0, mega_flare);
    lk::yes_no(&mut e, true);
    lk::aim(&mut e, &[wurm], &[]);
    lk::settle(&mut e);
    let dragon = e
        .state()
        .battlefield_seen()
        .find(|&id| e.state().object(id).is_some_and(|o| o.token.is_some()))
        .expect("a Dragon token");
    assert_eq!(pt(&e, dragon), (6, 6));
    assert!(keywords(&e, dragon).contains(KeywordSet::FLYING));
    assert!(dead(&e, wurm), "6 damage to a 6/4");
}

/// "For each opponent, destroy up to one target artifact or enchantment that
/// player controls."
#[test]
fn dismantling_wave_destroys_one_permanent_of_an_opponent() {
    Duelled {
        card: card_index("25012c1f-c069-43d7-b930-a3a5a7eb1389"),
        play: Play::Cast(&[(ManaColor::White, 3)]),
        theirs: [index::SOL_RING, index::GLORIOUS_ANTHEM],
        other: index::GRIZZLY_BEARS,
        happened: dead,
    }
    .takes_one_of_the_one_opponent();
}

/// "Cycling {6}{W}{W}" and "When you cycle this card, destroy all artifacts and
/// enchantments."
#[test]
fn a_cycled_dismantling_wave_destroys_them_all() {
    let wave = card_index("25012c1f-c069-43d7-b930-a3a5a7eb1389");
    let mut e = lk::game_at(
        FIXED,
        SEED,
        &[index::SOL_RING],
        &[index::GLORIOUS_ANTHEM, index::GRIZZLY_BEARS],
        &[wave],
        &[],
    );
    let ring = lk::obj(&e, P0, index::SOL_RING);
    let anthem = lk::obj(&e, P1, index::GLORIOUS_ANTHEM);
    let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    let card = in_hand(&e, P0, wave).expect("in hand");
    let cards = lk::cards_in_hand(&e, P0);
    lk::float(&mut e, P0, &[(ManaColor::White, 8)]);
    activate(&mut e, P0, wave, 0);
    lk::settle(&mut e);
    assert!(dead(&e, card) && dead(&e, ring) && dead(&e, anthem));
    assert!(!dead(&e, bears));
    assert_eq!(lk::cards_in_hand(&e, P0), cards, "one discarded, one drawn");
}

/// "For any number of opponents, destroy target nonland permanent that player
/// controls."
#[test]
fn windgrace_s_judgment_destroys_one_permanent_of_an_opponent() {
    Duelled {
        card: card_index("de1ca6ed-b275-4f62-ba05-f31b3659b352"),
        play: Play::Cast(&[(ManaColor::Black, 4), (ManaColor::Green, 1)]),
        theirs: [index::SOL_RING, index::GRIZZLY_BEARS],
        other: forest(),
        happened: dead,
    }
    .takes_one_of_the_one_opponent();
}

/// The same at a table of three: one question for each opponent, and each
/// offers only that player's permanents.
#[test]
fn windgrace_s_judgment_asks_about_one_opponent_after_the_other() {
    let p2 = PlayerId::new(2);
    let judgment = card_index("de1ca6ed-b275-4f62-ba05-f31b3659b352");
    let mut e = Duel::table(SEED, forest(), 3)
        .battlefield(1, &[index::GRIZZLY_BEARS, index::HILL_GIANT])
        .battlefield(2, &[index::GRIZZLY_BEARS, index::HILL_GIANT])
        .hand(0, &[judgment])
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: FIXED,
            ..baylee_core::preset::HouseRules::default()
        })
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let boards = [P1, p2]
        .map(|seat| [index::GRIZZLY_BEARS, index::HILL_GIANT].map(|card| lk::obj(&e, seat, card)));
    lk::float(&mut e, P0, &[(ManaColor::Black, 4), (ManaColor::Green, 1)]);
    cast_with_floating(&mut e, P0, judgment);
    for [bears, giant] in boards {
        let Pending::ChooseTargets { options, max, .. } = e.pending().clone() else {
            panic!("one question for each opponent, got {:?}", e.pending())
        };
        assert_eq!(max, 1);
        assert_eq!(options.len(), 2, "one opponent's permanents");
        assert!(options.contains(&bears) && options.contains(&giant));
        lk::aim(&mut e, &[giant], &[]);
    }
    lk::settle(&mut e);
    for [bears, giant] in boards {
        assert!(dead(&e, giant) && !dead(&e, bears));
    }
}

/// "For each opponent, gain control of up to one target artifact that player
/// controls."
#[test]
fn bilbo_s_burglaring_takes_one_artifact_of_an_opponent() {
    Duelled {
        card: card_index("b98f6ff6-780f-420e-af22-67c9834db2a9"),
        play: Play::Cast(&[(ManaColor::Blue, 6)]),
        theirs: [index::SOL_RING, index::ORNITHOPTER],
        other: index::GRIZZLY_BEARS,
        happened: taken,
    }
    .takes_one_of_the_one_opponent();
}

/// "For each opponent, you create a token that's a copy of up to one target
/// creature that player controls."
#[test]
fn elminster_s_simulacrum_copies_one_creature_of_an_opponent() {
    Duelled {
        card: card_index("3bb32408-81d3-4d0c-8674-1a1c5e3feb3b"),
        play: Play::Cast(&[(ManaColor::Blue, 6)]),
        theirs: [index::GRIZZLY_BEARS, index::HILL_GIANT],
        other: index::SOL_RING,
        happened: copied,
    }
    .takes_one_of_the_one_opponent();
}

/// "−2: For each opponent, return up to one target nonland permanent that
/// player controls to its owner's hand."
#[test]
fn venser_visionary_traveler_returns_one_permanent_of_an_opponent() {
    Duelled {
        card: card_index("f4a64308-5f24-47c0-83f9-ee16a3b4f143"),
        play: Play::Activate(2),
        theirs: [index::SOL_RING, index::GRIZZLY_BEARS],
        other: forest(),
        happened: returned,
    }
    .takes_one_of_the_one_opponent();
}

/// "+1: Exile up to one other target permanent you control. At the beginning of
/// the next end step, return that card to the battlefield under its owner's
/// control" and "Each nontoken creature you control that wasn't cast from your
/// hand enters with two additional +1/+1 counters on it."
#[test]
fn venser_visionary_traveler_returns_your_creature_with_two_counters() {
    let venser = card_index("f4a64308-5f24-47c0-83f9-ee16a3b4f143");
    let mut e = lk::game_at(
        FIXED,
        SEED,
        &[venser, index::HILL_GIANT],
        &[],
        &[index::GRIZZLY_BEARS],
        &[],
    );
    lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    lk::cast_at(&mut e, P0, index::GRIZZLY_BEARS, &[], &[]);
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    assert_eq!(pt(&e, bears), (2, 2), "cast from hand");
    let giant = lk::obj(&e, P0, index::HILL_GIANT);
    lk::use_ability(&mut e, P0, venser, 1, &[giant], &[]);
    assert_eq!(lk::zone_of(&e, giant), Zone::Exile);
    reach_their_main_phase(&mut e, P1);
    let giant = lk::obj(&e, P0, index::HILL_GIANT);
    assert_eq!(pt(&e, giant), (5, 5), "returned, not cast from hand");
}

/// "−2: For each opponent, return up to one target artifact or creature that
/// player controls to its owner's hand."
#[test]
fn the_theorist_jace_beleren_returns_one_permanent_of_an_opponent() {
    Duelled {
        card: card_index("89a6e876-0b00-4671-9652-766fd7ef9bf2"),
        play: Play::Activate(2),
        theirs: [index::SOL_RING, index::GRIZZLY_BEARS],
        other: index::GLORIOUS_ANTHEM,
        happened: returned,
    }
    .takes_one_of_the_one_opponent();
}
