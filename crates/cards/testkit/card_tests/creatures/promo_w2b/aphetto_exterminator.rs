//! `crates/cards/sets/2003/src/lgn/aphetto_exterminator.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn aphetto_exterminator() -> CardIndex {
    card_index("a3bf5d18-77d5-4881-916c-cc125e621b6e")
}

/// Aphetto Exterminator ({2}{B} 3/1 Human Wizard, Morph {3}{B}):
/// "When this creature is turned face up, target creature gets -3/-3 until end of turn."
#[test]
fn aphetto_exterminator_morphs_and_gives_target_creature_minus_three_minus_three() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::HILL_GIANT],
        &[aphetto_exterminator()],
        &[],
    );
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);

    // Cast face down as a 2/2 for {3}.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, aphetto_exterminator());
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        let morph = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Disguise))
            .expect("face-down morph cast offered");
        e.apply(lk::P0, PlayerAction::ChooseMode(morph)).unwrap();
    }
    lk::settle(&mut e);

    let exterm = lk::obj(&e, lk::P0, aphetto_exterminator());
    assert!(
        e.state()
            .object(exterm)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, exterm), (2, 2));

    // Turn face up for {3}{B}: triggers -3/-3 until EOT and kills the 3/3 Hill Giant.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 3)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: exterm,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[giant], &[]);
    lk::settle(&mut e);

    assert!(
        !e.state()
            .object(exterm)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, exterm), (3, 1));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert!(in_graveyard(&e, lk::P1, index::HILL_GIANT).is_some());
}
