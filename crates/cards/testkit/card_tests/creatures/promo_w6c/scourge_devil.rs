//! `cards/sets/2008/src/ala/scourge_devil.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_engine::event::Cause;

fn scourge_devil() -> CardIndex {
    card_index("3ee65210-547f-4375-8f9a-3484d963339f")
}

#[test]
fn scourge_devil_pumps_team_on_etb_and_unearths_with_haste() {
    let mut e = lk::game(
        SEED,
        &[llanowar_elves()],
        &[],
        &[scourge_devil(), scourge_devil()],
        &[],
    );
    let elf = lk::obj(&e, lk::P0, llanowar_elves());
    let second_devil = e
        .state()
        .zones
        .list(ZoneLocation::Hand(lk::P0))
        .iter()
        .copied()
        .next_back()
        .unwrap();

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 5)]);
    cast_with_floating(&mut e, lk::P0, scourge_devil());
    lk::settle(&mut e);
    let devil = lk::obj(&e, lk::P0, scourge_devil());
    assert_eq!(pt(&e, devil), (4, 3));
    assert_eq!(pt(&e, elf), (2, 1));

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, devil), (3, 3));
    assert_eq!(pt(&e, elf), (1, 1));

    reach_their_main_phase(&mut e, lk::P0);
    e.dev_state_mut(lk::P0)
        .unwrap()
        .move_object(
            second_devil,
            ZoneLocation::Graveyard(lk::P0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    e.refresh_offer();

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 3)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: second_devil,
            ability_index: 0,
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, second_devil), Zone::Battlefield);
    assert!(keywords(&e, second_devil).contains(KeywordSet::HASTE));
    assert_eq!(pt(&e, devil), (4, 3));

    let _ = lk::attack(&mut e, &[second_devil]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 16);

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(lk::zone_of(&e, second_devil), Zone::Exile);
}
