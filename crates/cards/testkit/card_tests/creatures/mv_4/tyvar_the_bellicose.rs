//! Tyvar the Bellicose, played: attacking Elves are deadly, and a creature grows once a turn by the mana it makes.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("a21d321b-2172-4577-a05b-399a019e3448")
}

#[test]
fn a_mana_creature_grows_once_each_turn() {
    let mut e = kit::game_now(SEED, &[card(), llanowar_elves(), forest()], &[], &[], &[]);
    let elves = kit::obj(&e, P0, llanowar_elves());
    let p1p1 = baylee_cards_dsl::CounterKind::P1P1;
    activate(&mut e, P0, llanowar_elves(), 0);
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, elves, p1p1), 1, "one mana, one counter");
    e.dev_state_mut(P0).unwrap().set_tapped(elves, false);
    e.refresh_offer();
    activate(&mut e, P0, llanowar_elves(), 0);
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, elves, p1p1), 1, "only once each turn");
    let land = lands_of(&e, P0)[0];
    e.apply(P0, PlayerAction::ActivateManaAbility { source: land })
        .unwrap();
    kit::settle(&mut e);
    assert_eq!(
        counters_on(&e, elves, p1p1),
        1,
        "a land's mana is not this creature's"
    );
    kit::next_main(&mut e, P0);
    activate(&mut e, P0, llanowar_elves(), 0);
    kit::settle(&mut e);
    assert_eq!(
        counters_on(&e, elves, p1p1),
        2,
        "once each turn, and it is another turn"
    );
}

/// "Equal to the amount of mana this creature produced."
#[test]
fn a_creature_that_makes_two_mana_gets_two_counters() {
    let myr = index::PALLADIUM_MYR;
    let mut e = kit::game_now(SEED, &[card(), myr], &[], &[], &[]);
    let body = kit::obj(&e, P0, myr);
    activate(&mut e, P0, myr, 0);
    kit::settle(&mut e);
    let p1p1 = baylee_cards_dsl::CounterKind::P1P1;
    assert_eq!(counters_on(&e, body, p1p1), 2);
}

#[test]
fn only_the_attacking_elves_become_deadly() {
    let mut e = kit::game_now(
        SEED,
        &[card(), llanowar_elves(), index::CYLIAN_ELF, gray_ogre()],
        &[],
        &[],
        &[],
    );
    let tyvar = kit::obj(&e, P0, card());
    let [elves, scout, ogre] =
        [llanowar_elves(), index::CYLIAN_ELF, gray_ogre()].map(|c| kit::obj(&e, P0, c));
    let deathtouch = baylee_cards_dsl::KeywordSet::DEATHTOUCH;
    kit::attack(&mut e, &[tyvar, scout, ogre]);
    kit::settle(&mut e);
    assert!(keywords(&e, tyvar).contains(deathtouch) && keywords(&e, scout).contains(deathtouch));
    assert!(!keywords(&e, elves).contains(deathtouch), "it stayed home");
    assert!(!keywords(&e, ogre).contains(deathtouch), "no Elf");
    kit::next_main(&mut e, P0);
    assert!(!keywords(&e, scout).contains(deathtouch));
}
