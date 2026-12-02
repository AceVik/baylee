//! `crates/cards/sets/2004/src/chk/kitsune_healer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn kitsune_healer() -> CardIndex {
    card_index("9c6bd752-e3c8-408c-96f4-16405a653161")
}

/// Kitsune Healer ({3}{W} 2/2 Fox Cleric):
/// "{T}: Prevent the next 1 damage that would be dealt to any target this turn."
/// "{T}: Prevent all damage that would be dealt to target legendary creature
/// this turn."
#[test]
fn kitsune_healer_prevents_next_1_damage_to_any_target() {
    let mut e = lk::game(
        SEED,
        &[kitsune_healer()],
        &[],
        &[index::LIGHTNING_BOLT],
        &[],
    );

    // Ability 0: prevent next 1 damage to P0 -> Lightning Bolt deals 2 instead of 3.
    lk::use_ability(&mut e, lk::P0, kitsune_healer(), 0, &[], &[lk::P0]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[], &[lk::P0]);
    assert_eq!(lk::life(&e, lk::P0), 18);
}

#[test]
fn kitsune_healer_prevents_all_damage_to_target_legendary_creature() {
    let mut e = lk::game(
        SEED,
        &[
            kitsune_healer(),
            index::ISAMARU_HOUND_OF_KONDA,
            index::GRIZZLY_BEARS,
        ],
        &[],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let healer = lk::obj(&e, lk::P0, kitsune_healer());
    let isamaru = lk::obj(&e, lk::P0, index::ISAMARU_HOUND_OF_KONDA);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);

    // Ability 1 targets only legendary creatures.
    activate(&mut e, lk::P0, kitsune_healer(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&isamaru));
    assert!(
        !options.contains(&bears) && !options.contains(&healer),
        "non-legendary creatures are excluded"
    );
    lk::aim(&mut e, &[isamaru], &[]);
    lk::settle(&mut e);

    // Lightning Bolt deals 0 damage to Isamaru (a 2/2 that would otherwise die).
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[isamaru], &[]);
    assert_eq!(lk::zone_of(&e, isamaru), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, isamaru), 0);
}
