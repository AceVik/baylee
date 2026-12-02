//! `crates/cards/sets/2003/src/lgn/daru_sanctifier.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn daru_sanctifier() -> CardIndex {
    card_index("7e81539e-b790-41eb-bd5e-d1de130b46a1")
}

/// Daru Sanctifier ({3}{W} 1/4 Human Cleric, Morph {1}{W}):
/// "When this creature is turned face up, destroy target enchantment."
#[test]
fn daru_sanctifier_turns_face_up_and_destroys_target_enchantment() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::GLORIOUS_ANTHEM, index::GRIZZLY_BEARS],
        &[daru_sanctifier()],
        &[],
    );
    let anthem = lk::obj(&e, lk::P1, index::GLORIOUS_ANTHEM);
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
    assert_eq!(
        pt(&e, bears),
        (3, 3),
        "Glorious Anthem buffs opponent's Bears"
    );

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, daru_sanctifier());
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        let morph = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Disguise))
            .expect("morph cast offered");
        e.apply(lk::P0, PlayerAction::ChooseMode(morph)).unwrap();
    }
    lk::settle(&mut e);

    let sanctifier = lk::obj(&e, lk::P0, daru_sanctifier());
    assert!(
        e.state()
            .object(sanctifier)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );

    // Flip face up for {1}{W}: target menu offers only enchantments, destroys Glorious Anthem.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: sanctifier,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options, vec![anthem], "only enchantments may be targeted");
    lk::aim(&mut e, &[anthem], &[]);
    lk::settle(&mut e);

    assert_eq!(pt(&e, sanctifier), (1, 4));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert!(in_graveyard(&e, lk::P1, index::GLORIOUS_ANTHEM).is_some());
    assert_eq!(pt(&e, bears), (2, 2));
}
