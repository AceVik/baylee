//! `crates/cards/sets/2007/src/lrw/kithkin_harbinger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn kithkin_harbinger() -> CardIndex {
    card_index("a3d68848-e8cc-497c-951b-e7111f6d5142")
}

fn burrenton_forge_tender() -> CardIndex {
    card_index("70bb275b-3458-4690-a50f-b231fbf0bccb")
}

#[test]
fn kithkin_harbinger_tutors_kithkin_to_top_of_library() {
    let (mut e, p0, _p1) = cr_start(
        Duel::new(SEED, plains()).hand(0, &[kithkin_harbinger(), burrenton_forge_tender()]),
    );
    let kithkin = hand_to_library_top(&mut e, p0, burrenton_forge_tender());
    float_all_mana(&mut e, p0, 3);
    cast_with_floating(&mut e, p0, kithkin_harbinger());
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseCards { .. })
    });
    choose_objects(&mut e, p0, vec![kithkin]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state()
            .zones
            .list(ZoneLocation::Library(p0))
            .last()
            .copied(),
        Some(kithkin)
    );
}
