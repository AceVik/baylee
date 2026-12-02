//! `crates/cards/sets/2003/src/lgn/daru_mender.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn daru_mender() -> CardIndex {
    card_index("6072c129-9525-4630-b31a-d5d61a944d02")
}

/// Daru Mender ({W} 1/1 Human Cleric, Morph {W}):
/// "When this creature is turned face up, regenerate target creature."
#[test]
fn daru_mender_turns_face_up_and_regenerates_target_creature() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[],
        &[daru_mender(), index::LIGHTNING_BOLT],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);

    // Cast face down as 2/2 for {3}.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, daru_mender());
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        let morph = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Disguise))
            .expect("morph cast offered");
        e.apply(lk::P0, PlayerAction::ChooseMode(morph)).unwrap();
    }
    lk::settle(&mut e);

    let mender = lk::obj(&e, lk::P0, daru_mender());
    assert!(
        e.state()
            .object(mender)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, mender), (2, 2));

    // Turn face up for {W}: trigger puts a regeneration shield on Grizzly Bears.
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: mender,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    assert_eq!(pt(&e, mender), (1, 1));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    // Lethal Lightning Bolt is replaced by regeneration: Bears survives, tapped with 0 damage.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[bears], &[]);
    assert!(on_battlefield(&e, lk::P0, index::GRIZZLY_BEARS).is_some());
    assert!(lk::tapped(&e, bears));
    assert_eq!(lk::damage_on(&e, bears), 0);
}
