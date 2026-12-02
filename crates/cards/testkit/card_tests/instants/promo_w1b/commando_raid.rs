//! `cards/instants/promo_w1b/commando_raid.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn commando_raid() -> CardIndex {
    card_index("3bd57758-00a6-4d49-b1fc-b14f8203da0b")
}

#[test]
fn commando_raid_deals_power_damage_to_damaged_players_creature_and_expires_at_eot() {
    let mut engine = lk::game(
        SEED,
        &[index::HILL_GIANT],
        &[grizzly_bears(), index::CRAW_WURM],
        &[commando_raid()],
        &[],
    );
    let giant = lk::obj(&engine, lk::P0, index::HILL_GIANT);
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());
    let wurm = lk::obj(&engine, lk::P1, index::CRAW_WURM);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut engine, lk::P0, commando_raid());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected creature target choice");
    };
    assert!(options.contains(&giant));
    assert!(!options.contains(&bears) && !options.contains(&wurm));
    lk::aim(&mut engine, &[giant], &[]);
    lk::settle(&mut engine);

    // Attack with 3/3 Hill Giant unblocked -> deals 3 damage to P1, triggers against P1 creatures only.
    let _ = lk::attack(&mut engine, &[giant]);
    lk::block(&mut engine, &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        unreachable!();
    };
    assert!(options.contains(&bears) && options.contains(&wurm));
    assert!(!options.contains(&giant));
    lk::aim(&mut engine, &[bears], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut engine, true);
    lk::through_combat(&mut engine);

    assert_eq!(lk::life(&engine, lk::P1), 17);
    assert!(in_graveyard(&engine, lk::P1, grizzly_bears()).is_some());
    assert_eq!(lk::damage_on(&engine, wurm), 0);

    // Next own turn combat: granted trigger wore off at EOT.
    kit::walk_to_next_own_main(&mut engine, lk::P0);
    let _ = lk::attack(&mut engine, &[giant]);
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
    assert_eq!(lk::life(&engine, lk::P1), 14);
    assert_eq!(lk::damage_on(&engine, wurm), 0);
}

#[test]
fn commando_raid_may_trigger_can_be_declined() {
    let mut engine = lk::game(
        SEED,
        &[index::HILL_GIANT],
        &[grizzly_bears()],
        &[commando_raid()],
        &[],
    );
    let giant = lk::obj(&engine, lk::P0, index::HILL_GIANT);
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());

    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 3)]);
    lk::cast_at(&mut engine, lk::P0, commando_raid(), &[giant], &[]);

    let _ = lk::attack(&mut engine, &[giant]);
    lk::block(&mut engine, &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut engine, &[bears], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut engine, false);
    lk::through_combat(&mut engine);

    assert!(on_battlefield(&engine, lk::P1, grizzly_bears()).is_some());
    assert_eq!(lk::damage_on(&engine, bears), 0);
}
