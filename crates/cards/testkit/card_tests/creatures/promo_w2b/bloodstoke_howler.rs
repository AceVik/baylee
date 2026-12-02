//! `crates/cards/sets/2003/src/lgn/bloodstoke_howler.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn bloodstoke_howler() -> CardIndex {
    card_index("41fa3954-119b-4ff2-ad56-9105482f6b7c")
}

/// Bloodstoke Howler ({5}{R} 3/4 Beast, Morph {6}{R}):
/// "When this creature is turned face up, Beast creatures you control get +3/+0
/// until end of turn."
#[test]
fn bloodstoke_howler_turns_face_up_and_pumps_only_your_beasts_until_eot() {
    let mut e = lk::game(
        SEED,
        &[index::LEATHERBACK_BALOTH, index::GRIZZLY_BEARS],
        &[index::LEATHERBACK_BALOTH],
        &[bloodstoke_howler()],
        &[],
    );
    let my_baloth = lk::obj(&e, lk::P0, index::LEATHERBACK_BALOTH);
    let my_bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let opp_baloth = lk::obj(&e, lk::P1, index::LEATHERBACK_BALOTH);

    // Cast face down as 2/2 for {3}.
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, bloodstoke_howler());
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        let morph = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Disguise))
            .expect("morph cast offered");
        e.apply(lk::P0, PlayerAction::ChooseMode(morph)).unwrap();
    }
    lk::settle(&mut e);

    let howler = lk::obj(&e, lk::P0, bloodstoke_howler());
    assert!(
        e.state()
            .object(howler)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, howler), (2, 2));

    // Turn face up for {6}{R}: Howler (3/4 -> 6/4) and your Baloth (4/5 -> 7/5) get +3/+0.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 6)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: howler,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(
        pt(&e, howler),
        (6, 4),
        "Howler itself is a Beast you control"
    );
    assert_eq!(pt(&e, my_baloth), (7, 5), "your other Beast gets +3/+0");
    assert_eq!(pt(&e, my_bears), (2, 2), "non-Beast creature untouched");
    assert_eq!(pt(&e, opp_baloth), (4, 5), "opponent's Beast untouched");

    // Reverts at end of turn.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(pt(&e, howler), (3, 4));
    assert_eq!(pt(&e, my_baloth), (4, 5));
}
