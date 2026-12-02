//! `crates/cards/sets/2003/src/lgn/defender_of_the_order.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn defender_of_the_order() -> CardIndex {
    card_index("f9f4c574-ddbe-4ebc-bfda-29cf3e4b7c44")
}

/// Defender of the Order ({3}{W} 2/4 Human Cleric, Morph {W}{W}):
/// "When this creature is turned face up, creatures you control get +0/+2
/// until end of turn."
#[test]
fn defender_of_the_order_turns_face_up_and_gives_your_creatures_plus_0_2_until_eot() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[defender_of_the_order()],
        &[],
    );
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, defender_of_the_order());
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        let morph = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Disguise))
            .expect("morph cast offered");
        e.apply(lk::P0, PlayerAction::ChooseMode(morph)).unwrap();
    }
    lk::settle(&mut e);

    let defender = lk::obj(&e, lk::P0, defender_of_the_order());
    assert_eq!(pt(&e, defender), (2, 2));

    // Turn face up for {W}{W}: Defender (2/4 -> 2/6) and Bears (2/2 -> 2/4) get +0/+2.
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 2)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: defender,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(pt(&e, defender), (2, 6));
    assert_eq!(pt(&e, bears), (2, 4));
    assert_eq!(pt(&e, giant), (3, 3), "opponent's creature untouched");

    // Reverts at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, defender), (2, 4));
    assert_eq!(pt(&e, bears), (2, 2));
}
