//! `cards/creatures/ons/daunting_defender.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn daunting_defender() -> CardIndex {
    card_index("618f29e1-0ea0-4457-91a6-7210f7619c9a")
}

/// Daunting Defender ({4}{W} 3/3 Human Cleric):
/// "If a source would deal damage to a Cleric creature you control, prevent 1
/// of that damage."
#[test]
fn daunting_defender_prevents_one_damage_to_your_clerics_only() {
    let mut e = lk::game(
        SEED,
        &[
            daunting_defender(),
            samite_healer(),
            grizzly_bears(),
            prodigal_sorcerer(),
        ],
        &[samite_healer()],
        &[index::PYROCLASM],
        &[],
    );
    let defender = lk::obj(&e, lk::P0, daunting_defender());
    let p0_healer = lk::obj(&e, lk::P0, samite_healer());
    let p1_healer = lk::obj(&e, lk::P1, samite_healer());

    activate(&mut e, lk::P0, prodigal_sorcerer(), 0);
    lk::aim(&mut e, &[p0_healer], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, p0_healer), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, p0_healer), 0);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    activate(&mut e, lk::P0, prodigal_sorcerer(), 0);
    lk::aim(&mut e, &[p1_healer], &[]);
    lk::settle(&mut e);

    assert!(
        in_graveyard(&e, lk::P1, samite_healer()).is_some(),
        "opponent's Cleric receives no prevention from your Daunting Defender"
    );

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 1)],
    );
    lk::cast_at(&mut e, lk::P0, index::PYROCLASM, &[], &[]);

    assert!(
        in_graveyard(&e, lk::P0, grizzly_bears()).is_some(),
        "non-Cleric creature takes full 2 Pyroclasm damage and dies"
    );
    assert_eq!(lk::zone_of(&e, defender), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, defender), 1);
}
