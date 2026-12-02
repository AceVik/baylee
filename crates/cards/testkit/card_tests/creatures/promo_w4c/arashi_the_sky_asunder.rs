//! Arashi, the Sky Asunder — {3}{G}{G} — Legendary Creature — Spirit (5/5)
//! "{X}{G}, {T}: Arashi deals X damage to target creature with flying.
//!  Channel — {X}{G}{G}, Discard this card: It deals X damage to each creature with flying."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn arashi_the_sky_asunder() -> CardIndex {
    card_index("9277b680-a146-4d4f-9649-39cddafdb585")
}

fn ornithopter() -> CardIndex {
    card_index("a3a98bc9-caa0-49b7-951c-fe4e4f54e4ba")
}

#[test]
fn arashi_taps_for_single_flier_damage_and_channels_from_hand_to_all_fliers() {
    let mut e = lk::game(
        5,
        &[arashi_the_sky_asunder()],
        &[wind_drake(), grizzly_bears()],
        &[],
        &[],
    );
    let drake = lk::obj(&e, lk::P1, wind_drake());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 2)],
    );
    activate(&mut e, lk::P0, arashi_the_sky_asunder(), 0);
    e.apply(lk::P0, PlayerAction::ChooseNumber(2)).unwrap();
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected flier target prompt, got {:?}", e.pending());
    };
    assert!(options.contains(&drake));
    assert!(!options.contains(&bears));
    lk::aim(&mut e, &[drake], &[]);
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P1, wind_drake()).is_some());

    let mut e2 = lk::game(
        6,
        &[],
        &[wind_drake(), ornithopter(), grizzly_bears()],
        &[arashi_the_sky_asunder()],
        &[],
    );
    lk::float(
        &mut e2,
        lk::P0,
        &[(ManaColor::Green, 2), (ManaColor::Colorless, 2)],
    );
    activate(&mut e2, lk::P0, arashi_the_sky_asunder(), 1);
    e2.apply(lk::P0, PlayerAction::ChooseNumber(2)).unwrap();
    lk::settle(&mut e2);

    assert!(in_graveyard(&e2, lk::P0, arashi_the_sky_asunder()).is_some());
    assert!(in_graveyard(&e2, lk::P1, wind_drake()).is_some());
    assert!(in_graveyard(&e2, lk::P1, ornithopter()).is_some());
    assert!(on_battlefield(&e2, lk::P1, grizzly_bears()).is_some());
}
