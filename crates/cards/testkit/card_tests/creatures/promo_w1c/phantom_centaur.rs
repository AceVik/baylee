//! `cards/creatures/jud/phantom_centaur.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn phantom_centaur() -> CardIndex {
    card_index("9bb8c54b-1228-4b7c-8651-52cb5b0f6e72")
}

/// Phantom Centaur ({2}{G}{G} 2/0 Centaur Spirit):
/// "Protection from black"
/// "This creature enters with three +1/+1 counters on it."
/// "If damage would be dealt to this creature, prevent that damage. Remove a
/// +1/+1 counter from this creature."
#[test]
fn phantom_centaur_pro_black_and_prevents_damage_by_removing_one_counter() {
    let mut e = lk::game(
        SEED,
        &[savannah_lions()],
        &[scathe_zombies(), grizzly_bears()],
        &[phantom_centaur()],
        &[index::TERROR],
    );
    let lions = lk::obj(&e, lk::P0, savannah_lions());
    let zombies = lk::obj(&e, lk::P1, scathe_zombies());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut e, lk::P0, phantom_centaur());
    lk::settle(&mut e);

    let centaur = lk::obj(&e, lk::P0, phantom_centaur());
    assert_eq!(pt(&e, centaur), (5, 3));
    assert_eq!(counters_on(&e, centaur, CounterKind::P1P1), 3);

    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut e, lk::P1, index::TERROR);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Terror target choice, got {:?}", e.pending());
    };
    assert!(!options.contains(&centaur));
    assert!(options.contains(&lions));
    lk::aim(&mut e, &[lions], &[]);
    lk::settle(&mut e);

    reach_their_main_phase(&mut e, lk::P0);
    let offer = lk::attack(&mut e, &[centaur]);
    assert!(
        !lk::may_block(&offer, zombies, centaur),
        "black creature cannot block Phantom Centaur"
    );
    assert!(lk::may_block(&offer, bears, centaur));
    lk::block(&mut e, &[(bears, centaur)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert_eq!(counters_on(&e, centaur, CounterKind::P1P1), 2);
    assert_eq!(pt(&e, centaur), (4, 2));
    assert_eq!(lk::damage_on(&e, centaur), 0);
}

#[test]
fn phantom_centaur_prevents_damage_even_at_zero_counters_when_toughness_boosted() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[
            phantom_centaur(),
            index::HOLY_STRENGTH,
            index::SHOCK,
            index::SHOCK,
            index::SHOCK,
            index::SHOCK,
        ],
        &[],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut e, lk::P0, phantom_centaur());
    lk::settle(&mut e);
    let centaur = lk::obj(&e, lk::P0, phantom_centaur());

    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut e, lk::P0, index::HOLY_STRENGTH, &[centaur], &[]);
    assert_eq!(pt(&e, centaur), (6, 5));

    for _ in 0..3 {
        lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
        lk::cast_at(&mut e, lk::P0, index::SHOCK, &[centaur], &[]);
    }
    assert_eq!(counters_on(&e, centaur, CounterKind::P1P1), 0);
    assert_eq!(pt(&e, centaur), (3, 2));
    assert_eq!(lk::damage_on(&e, centaur), 0);

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::SHOCK, &[centaur], &[]);
    assert_eq!(lk::zone_of(&e, centaur), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, centaur), 0);
    assert_eq!(counters_on(&e, centaur, CounterKind::P1P1), 0);
}
