//! `cards/creatures/artifacts/mv_4/dragon_man_reformed_robot.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn dragon_man() -> CardIndex {
    card_index("c03ca2e6-fcce-4018-952f-1c451ab92cfd")
}

/// Puts `seat`'s copy into the graveyard and walks to player 0's second main
/// phase, so that the game has taken notice of it.
fn buried(e: &mut Engine<RegistryLookup>, seat: PlayerId) -> ObjectId {
    let dragon = kit::into_graveyard(e, seat, dragon_man());
    pass_until(e, |e| {
        e.state().turn.phase == Phase::SecondMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    dragon
}

const COST: &[(ManaColor, u32)] = &[
    (ManaColor::White, 1),
    (ManaColor::Blue, 1),
    (ManaColor::Colorless, 2),
];

fn offered(e: &Engine<RegistryLookup>, card: ObjectId) -> bool {
    matches!(e.pending(), Pending::Priority { legal, .. } if legal.castable.contains(&card))
}

/// The greatest mana value, not the sum, among what you control on the
/// battlefield and your own graveyard, creatures aside. An opponent's cards
/// count for nothing, until you control one.
#[test]
fn its_power_is_the_greatest_noncreature_mana_value() {
    let mut e = kit::game_now(
        SEED,
        &[dragon_man(), forest(), index::SERRA_ANGEL],
        &[index::DARKSTEEL_FORGE],
        &[
            index::CAREFUL_STUDY,
            index::AIR_ELEMENTAL,
            index::DIVINATION,
            index::GILDED_LOTUS,
            index::WORD_OF_SEIZING,
        ],
        &[index::DARKSTEEL_FORGE],
    );
    let dragon = kit::obj(&e, P0, dragon_man());
    assert_eq!(pt(&e, dragon), (0, 5), "a land's mana value is 0");
    kit::into_graveyard(&mut e, P1, index::DARKSTEEL_FORGE);
    let air = in_hand(&e, P0, index::AIR_ELEMENTAL).unwrap();
    let land = kit::top_of(&e, P0, 1)[0];
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    kit::cast_until_asked(&mut e, P0, index::CAREFUL_STUDY);
    kit::choose(&mut e, &[air, land]);
    assert_eq!(kit::zone_of(&e, air), Zone::Graveyard);
    assert_eq!(
        pt(&e, dragon),
        (1, 5),
        "the sorcery: a creature card is not asked, nor is their graveyard"
    );
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    kit::cast_at(&mut e, P0, index::DIVINATION, &[], &[]);
    assert_eq!(pt(&e, dragon), (3, 5), "the greatest, not the sum");
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 5)]);
    kit::cast_at(&mut e, P0, index::GILDED_LOTUS, &[], &[]);
    assert_eq!(pt(&e, dragon), (5, 5));
    // Their Forge costs nine and is mine until the turn ends.
    let forge = kit::obj(&e, P1, index::DARKSTEEL_FORGE);
    kit::float(&mut e, P0, &[(ManaColor::Red, 5)]);
    kit::cast_at(&mut e, P0, index::WORD_OF_SEIZING, &[forge], &[]);
    assert_eq!(pt(&e, dragon), (9, 5));
    kit::next_main(&mut e, P1);
    assert_eq!(pt(&e, dragon), (5, 5));
}

/// A card on the battlefield is asked what it is there: a crewed Vehicle is a
/// creature. A copy of Dragon Man counts for the one who controls the copy,
/// and without its ability it is as big as what took it away says.
#[test]
fn types_copies_and_lost_abilities() {
    let mut e = kit::game_now(
        SEED,
        &[dragon_man(), index::RENEGADE_FREIGHTER],
        &[index::GILDED_LOTUS],
        &[index::TURN_TO_FROG],
        &[index::CLONE],
    );
    let dragon = kit::obj(&e, P0, dragon_man());
    let freighter = kit::obj(&e, P0, index::RENEGADE_FREIGHTER);
    assert_eq!(pt(&e, dragon), (3, 5));
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Blue, 4)]);
    let clone = in_hand(&e, P1, index::CLONE).unwrap();
    kit::cast_until_asked(&mut e, P1, index::CLONE);
    kit::resolve_with(&mut e, &[dragon]);
    assert_eq!(pt(&e, clone), (5, 5), "their Lotus");
    assert_eq!(pt(&e, dragon), (3, 5));
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    kit::cast_at(&mut e, P0, index::TURN_TO_FROG, &[dragon], &[]);
    assert_eq!(pt(&e, dragon), (1, 1));
    // It crews the Freighter, which is no noncreature permanent then:
    // the instant in the graveyard is what is left.
    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, dragon), (3, 5));
    activate(&mut e, P0, index::RENEGADE_FREIGHTER, 0);
    kit::choose(&mut e, &[dragon]);
    kit::settle(&mut e);
    assert!(types(&e, freighter).contains(TypeSet::CREATURE));
    assert_eq!(pt(&e, dragon), (2, 5));
}

/// From the graveyard it costs its mana and a card, chosen by its owner, and
/// it may be done again and again. What was discarded may be what makes it
/// big.
#[test]
fn a_discarded_card_brings_it_back() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[dragon_man(), index::GILDED_LOTUS, index::MURDER],
        &[],
    );
    let dragon = buried(&mut e, P0);
    let lotus = in_hand(&e, P0, index::GILDED_LOTUS).unwrap();
    assert!(!offered(&e, dragon), "the discard replaces no mana");
    kit::float(&mut e, P0, COST);
    assert!(offered(&e, dragon));
    e.apply(P0, PlayerAction::CastSpell { card: dragon })
        .unwrap();
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!(player, P0);
    assert!(options.contains(&lotus));
    assert!(!options.contains(&dragon));
    kit::choose(&mut e, &[lotus]);
    assert_eq!(kit::zone_of(&e, lotus), Zone::Graveyard);
    kit::settle(&mut e);
    assert_eq!(kit::pool_total(&e, P0), 0);
    assert_eq!(pt(&e, dragon), (5, 5));
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    kit::cast_at(&mut e, P0, index::MURDER, &[dragon], &[]);
    assert_eq!(kit::zone_of(&e, dragon), Zone::Graveyard);
    // The hand is empty now, so there is nothing to discard.
    assert_eq!(kit::cards_in_hand(&e, P0), 0);
    kit::float(&mut e, P0, COST);
    assert!(!offered(&e, dragon));
}

/// From the hand nothing is discarded. Out of the graveyard it is still a
/// creature spell of its owner's: no instant timing and no one else.
#[test]
fn only_the_graveyard_asks_for_a_card() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[dragon_man(), index::SHOCK],
        &[dragon_man()],
    );
    let theirs = buried(&mut e, P1);
    let mine = in_hand(&e, P0, dragon_man()).unwrap();
    kit::float(&mut e, P0, COST);
    assert!(!offered(&e, theirs));
    cast_with_floating(&mut e, P0, dragon_man());
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, mine), Zone::Battlefield);
    assert_eq!(kit::cards_in_hand(&e, P0), 1);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P1),
    );
    kit::float(&mut e, P1, COST);
    assert!(!offered(&e, theirs), "not in another player's turn");
}

/// It flies.
#[test]
fn bears_cannot_block_it() {
    let mut e = kit::game_now(
        SEED,
        &[dragon_man()],
        &[index::GRIZZLY_BEARS, index::AIR_ELEMENTAL],
        &[],
        &[],
    );
    let dragon = kit::obj(&e, P0, dragon_man());
    let offer = kit::attack(&mut e, &[dragon]);
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    let air = kit::obj(&e, P1, index::AIR_ELEMENTAL);
    assert!(!kit::may_block(&offer, bears, dragon));
    assert!(kit::may_block(&offer, air, dragon));
}
