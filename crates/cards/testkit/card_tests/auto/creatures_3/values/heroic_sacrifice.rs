//! Heroic Sacrifice (MSC), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Choose target creature you control. Until end of turn, all damage that would
/// be dealt to you and creatures you control is dealt to the chosen creature
/// instead (if it's still on the battlefield). When that creature dies this
/// turn, put its counters on up to one target creature you control and draw a
/// card."
#[test]
fn heroic_sacrifice_sends_all_damage_to_one_creature_and_hands_on_its_counters() {
    let mut e = lk::game_now(
        SEED,
        &[index::HILL_GIANT, index::GRIZZLY_BEARS],
        &[],
        &[
            index::HEROIC_SACRIFICE,
            index::SHOCK,
            index::PYROCLASM,
            index::LIGHTNING_BOLT,
        ],
        &[],
    );
    let giant = lk::obj(&e, lk::P0, index::HILL_GIANT);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    lk::set_counters(&mut e, giant, CounterKind::P1P1, 2);
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 2)]);
    lk::cast_at(&mut e, lk::P0, index::HEROIC_SACRIFICE, &[giant], &[]);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::SHOCK, &[], &[lk::P0]);
    assert_eq!(lk::life(&e, lk::P0), 20);
    assert_eq!(lk::damage_on(&e, giant), 2);

    let held = lk::cards_in_hand(&e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut e, lk::P0, index::PYROCLASM);
    let offered = pass_until_targets(&mut e, lk::P0);
    assert_eq!(offered, [bears], "two for each of them: it died");
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::damage_on(&e, bears), 0);
    assert_eq!(counters_on(&e, bears, CounterKind::P1P1), 2);
    assert_eq!(lk::cards_in_hand(&e, lk::P0), held - 1 + 1);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[], &[lk::P0]);
    assert_eq!(lk::life(&e, lk::P0), 17, "it is no longer there");
}
