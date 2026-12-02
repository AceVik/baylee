//! `cards/instants/mv_3/snakeform.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::{index, subtypes};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "76ae07ce-ca0c-4308-b8bd-d999eea0a65f"
fn snakeform() -> CardIndex {
    card_index("76ae07ce-ca0c-4308-b8bd-d999eea0a65f")
}

/// Snakeform (`{2}{G/U}`): until end of turn, target creature loses all
/// abilities and becomes a 1/1 green Snake (replacing prior subtypes and
/// color), draws a card, and reverts after cleanup.
#[test]
fn snakeform_turns_target_into_1_1_green_snake_draws_and_reverts() {
    let mut engine = lk::game(SEED, &[], &[index::SERRA_ANGEL], &[snakeform()], &[]);
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);
    let lib_before = library_size(&engine, P0);

    // Hybrid {G/U} paid with green mana.
    lk::float(&mut engine, P0, &[(ManaColor::Green, 3)]);
    lk::cast_at(&mut engine, P0, snakeform(), &[angel], &[]);

    assert_eq!(pt(&engine, angel), (1, 1));
    let ch = engine
        .state()
        .object(angel)
        .expect("angel")
        .characteristics();
    assert_eq!(ch.colors, ColorSet::from_slice(&[Color::Green]));
    assert!(ch.subtypes.contains(subtypes::creature::SNAKE));
    assert!(!ch.subtypes.contains(subtypes::creature::ANGEL));
    assert!(!ch.keywords.contains(KeywordSet::FLYING));
    assert!(!ch.keywords.contains(KeywordSet::VIGILANCE));
    assert_eq!(library_size(&engine, P0), lib_before - 1, "drew 1 card");

    // Reverts to 4/4 white Angel with flying & vigilance next turn.
    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(pt(&engine, angel), (4, 4));
    let ch = engine
        .state()
        .object(angel)
        .expect("angel")
        .characteristics();
    assert_eq!(ch.colors, ColorSet::from_slice(&[Color::White]));
    assert!(ch.subtypes.contains(subtypes::creature::ANGEL));
    assert!(!ch.subtypes.contains(subtypes::creature::SNAKE));
    assert!(ch.keywords.contains(KeywordSet::FLYING));
    assert!(ch.keywords.contains(KeywordSet::VIGILANCE));
}
