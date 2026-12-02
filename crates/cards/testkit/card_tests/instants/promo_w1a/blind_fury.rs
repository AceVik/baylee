//! `cards/sets/1996/src/mir/blind_fury.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "5dbfd316-a0a9-4caa-99b1-069931d2aaa4"
fn blind_fury() -> CardIndex {
    card_index("5dbfd316-a0a9-4caa-99b1-069931d2aaa4")
}

/// `Blind Fury` ({2}{R}{R}): all creatures lose trample until end of turn, and
/// combat damage dealt by a creature to a creature this turn is doubled.
#[test]
fn blind_fury_removes_trample_and_doubles_creature_combat_damage() {
    let mut engine = lk::game(
        SEED,
        &[index::FANGREN_HUNTER, index::GRIZZLY_BEARS],
        &[index::OBSIANUS_GOLEM, index::LLANOWAR_ELVES],
        &[blind_fury()],
        &[],
    );
    let hunter = lk::obj(&engine, P0, index::FANGREN_HUNTER);
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let golem = lk::obj(&engine, P1, index::OBSIANUS_GOLEM);
    let elves = lk::obj(&engine, P1, index::LLANOWAR_ELVES);

    assert!(keywords(&engine, hunter).contains(KeywordSet::TRAMPLE));

    lk::float(&mut engine, P0, &[(ManaColor::Red, 4)]);
    lk::cast_at(&mut engine, P0, blind_fury(), &[], &[]);
    assert!(
        !keywords(&engine, hunter).contains(KeywordSet::TRAMPLE),
        "all creatures lose trample until end of turn"
    );

    lk::attack(&mut engine, &[hunter, bears]);
    lk::block(&mut engine, &[(elves, hunter), (golem, bears)]);
    lk::through_combat(&mut engine);

    assert_eq!(
        lk::life(&engine, P1),
        20,
        "without trample, excess damage does not carry over to the defending player"
    );
    assert!(in_graveyard(&engine, P1, index::LLANOWAR_ELVES).is_some());
    assert!(in_graveyard(&engine, P0, index::GRIZZLY_BEARS).is_some());
    assert_eq!(
        lk::damage_on(&engine, hunter),
        2,
        "1/1 Elf's 1 combat damage to Hunter is doubled to 2"
    );
    assert_eq!(
        lk::damage_on(&engine, golem),
        4,
        "2/2 Bears' 2 combat damage to Golem is doubled to 4"
    );

    reach_their_main_phase(&mut engine, P1);
    assert!(
        keywords(&engine, hunter).contains(KeywordSet::TRAMPLE),
        "trample loss wears off at end of turn"
    );
}

/// `Blind Fury` does not double noncombat damage or combat damage dealt to a player.
#[test]
fn blind_fury_leaves_player_combat_damage_and_noncombat_damage_undoubled() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::OBSIANUS_GOLEM],
        &[blind_fury(), shock()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let golem = lk::obj(&engine, P1, index::OBSIANUS_GOLEM);

    lk::float(&mut engine, P0, &[(ManaColor::Red, 5)]);
    lk::cast_at(&mut engine, P0, blind_fury(), &[], &[]);
    lk::cast_at(&mut engine, P0, shock(), &[golem], &[]);
    assert_eq!(
        lk::damage_on(&engine, golem),
        2,
        "noncombat damage from Shock is not doubled"
    );

    lk::attack(&mut engine, &[bears]);
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
    assert_eq!(
        lk::life(&engine, P1),
        18,
        "combat damage to a player is not doubled"
    );
}
