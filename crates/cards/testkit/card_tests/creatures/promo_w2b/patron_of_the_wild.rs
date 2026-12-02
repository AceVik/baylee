//! `crates/cards/sets/2003/src/lgn/patron_of_the_wild.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn patron_of_the_wild() -> CardIndex {
    card_index("7ba8ae5b-8025-40eb-969d-38a85eefe7d6")
}

/// Patron of the Wild ({G} 1/1 Elf, Morph {2}{G}):
/// "When this creature is turned face up, target creature gets +3/+3 until end of turn."
#[test]
fn patron_of_the_wild_turns_face_up_and_pumps_target_creature_until_eot() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[],
        &[patron_of_the_wild()],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, patron_of_the_wild());
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        let morph = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Disguise))
            .expect("morph cast offered");
        e.apply(lk::P0, PlayerAction::ChooseMode(morph)).unwrap();
    }
    lk::settle(&mut e);

    let patron = lk::obj(&e, lk::P0, patron_of_the_wild());
    assert_eq!(pt(&e, patron), (2, 2));

    // Turn face up for {2}{G}: Patron becomes 1/1 and target Grizzly Bears becomes 5/5 until EOT.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 2)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: patron,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(pt(&e, patron), (1, 1));
    assert_eq!(pt(&e, bears), (5, 5));

    // Reverts at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, bears), (2, 2));
}
