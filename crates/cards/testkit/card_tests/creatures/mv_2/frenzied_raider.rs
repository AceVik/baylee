//! Frenzied Raider, played: every boast of yours eggs it on.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1207881c-4c03-48e1-9ca7-a2330e8053d1")
}

#[test]
fn each_boast_is_a_counter_and_no_other_ability_is() {
    let mut e = kit::game_now(
        SEED,
        &[
            card(),
            index::GOLDMAW_CHAMPION,
            index::HAGI_MOB,
            index::PRODIGAL_PYROMANCER,
        ],
        &[gray_ogre()],
        &[],
        &[],
    );
    let [raider, champion, mob] =
        [card(), index::GOLDMAW_CHAMPION, index::HAGI_MOB].map(|c| kit::obj(&e, P0, c));
    let ogre = kit::obj(&e, P1, gray_ogre());
    let p1p1 = baylee_cards_dsl::CounterKind::P1P1;
    kit::use_ability(&mut e, P0, index::PRODIGAL_PYROMANCER, 0, &[], &[P1]);
    assert_eq!(counters_on(&e, raider, p1p1), 0, "no boast");
    kit::attack(&mut e, &[champion, mob]);
    kit::block(&mut e, &[]);
    kit::float(&mut e, P0, &[(ManaColor::White, 2), (ManaColor::Red, 2)]);
    kit::use_ability(&mut e, P0, index::GOLDMAW_CHAMPION, 0, &[ogre], &[]);
    assert_eq!(counters_on(&e, raider, p1p1), 1);
    kit::use_ability(&mut e, P0, index::HAGI_MOB, 0, &[], &[P1]);
    assert_eq!(counters_on(&e, raider, p1p1), 2);
}
