//! `cards/creatures/lgn/skinthinner.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn skinthinner() -> CardIndex {
    card_index("c4dee5fe-36f0-4155-9437-2c0504feba2c")
}

/// Skinthinner ({1}{B} 2/1 Zombie):
/// "Morph {3}{B}{B}"
/// "When this creature is turned face up, destroy target nonblack creature. It
/// can't be regenerated."
#[test]
fn skinthinner_morph_destroys_only_nonblack_creature() {
    let mut e = lk::game(
        SEED,
        &[],
        &[grizzly_bears(), scathe_zombies()],
        &[skinthinner()],
        &[],
    );
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let zombies = lk::obj(&e, lk::P1, scathe_zombies());

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, skinthinner());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let th = lk::obj(&e, lk::P0, skinthinner());
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 2), (ManaColor::Colorless, 3)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: th,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target prompt");
    };
    assert!(options.contains(&bears));
    assert!(!options.contains(&zombies));
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    assert_eq!(pt(&e, th), (2, 1));
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert_eq!(lk::zone_of(&e, zombies), Zone::Battlefield);
}
