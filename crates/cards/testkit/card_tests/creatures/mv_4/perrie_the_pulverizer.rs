//! Perrie, the Pulverizer, played: a shield counter on any creature, and an attack as
//! big as there are kinds of counters on its controller's permanents.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_cards_dsl::CounterKind;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("41d408dc-f6fe-45b2-b225-2ac25db9ad0f")
}

#[test]
fn it_shields_a_creature_of_anybodys() {
    let mut e = kit::game_now(SEED, &[], &[gray_ogre()], &[card()], &[]);
    let ogre = kit::obj(&e, P1, gray_ogre());
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Green, 2),
            (ManaColor::White, 1),
            (ManaColor::Blue, 1),
        ],
    );
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, ogre, CounterKind::Shield), 1);
}

#[test]
fn the_attack_counts_kinds_as_it_resolves() {
    let mut e = kit::game_now(
        SEED,
        &[card(), gray_ogre(), index::SOL_RING],
        &[serra_angel()],
        &[],
        &[],
    );
    let perrie = kit::obj(&e, P0, card());
    let ogre = kit::obj(&e, P0, gray_ogre());
    let ring = kit::obj(&e, P0, index::SOL_RING);
    let angel = kit::obj(&e, P1, serra_angel());
    kit::set_counters(&mut e, perrie, CounterKind::Shield, 2);
    kit::set_counters(&mut e, ring, CounterKind::Charge, 4);
    kit::set_counters(&mut e, angel, CounterKind::Stun, 1);
    kit::attack(&mut e, &[perrie]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(
        options.contains(&ogre) && !options.contains(&angel),
        "a creature you control"
    );
    kit::aim(&mut e, &[ogre], &[]);
    kit::set_counters(&mut e, ogre, CounterKind::Reach, 1);
    pass_until(&mut e, |e| stack_is_empty(e));
    assert_eq!(pt(&e, ogre), (5, 5), "shield, charge and reach");
    assert!(keywords(&e, ogre).contains(KeywordSet::TRAMPLE));
    assert_eq!(pt(&e, perrie), (3, 3));
}
