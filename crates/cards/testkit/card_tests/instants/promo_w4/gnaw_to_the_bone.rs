//! `cards/instants/mv_3/gnaw_to_the_bone.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "7b92ac54-3883-48cf-b01e-be9797dc1649"
fn gnaw_to_the_bone() -> CardIndex {
    card_index("7b92ac54-3883-48cf-b01e-be9797dc1649")
}

/// Gnaw to the Bone (`{2}{G}`, Flashback `{2}{G}`): gains 2 life for each
/// creature card in your graveyard (ignoring noncreatures and opponents'
/// graveyards), and can be flashed back for the same life gain before exiling.
#[test]
fn gnaw_to_the_bone_counts_only_your_graveyard_creatures_and_flashes_back() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[
            gnaw_to_the_bone(),
            index::GRIZZLY_BEARS,
            index::SAVANNAH_LIONS,
            index::SHOCK,
        ],
        &[index::HILL_GIANT],
    );
    hand_to_graveyard(&mut engine, P0, index::GRIZZLY_BEARS);
    hand_to_graveyard(&mut engine, P0, index::SAVANNAH_LIONS);
    hand_to_graveyard(&mut engine, P0, index::SHOCK);
    hand_to_graveyard(&mut engine, P1, index::HILL_GIANT);

    // Cast from hand: 2 creatures in P0's GY -> +4 life (20 -> 24).
    lk::float(&mut engine, P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut engine, P0, gnaw_to_the_bone());
    lk::settle(&mut engine);
    assert_eq!(lk::life(&engine, P0), 24);

    // Flashback ({2}{G}): +4 more life (24 -> 28) and exiles itself.
    let gy_card = in_graveyard(&engine, P0, gnaw_to_the_bone()).expect("in graveyard");
    lk::float(&mut engine, P0, &[(ManaColor::Green, 3)]);
    engine
        .apply(P0, PlayerAction::CastSpell { card: gy_card })
        .expect("cast via Flashback");
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let fb = options
            .iter()
            .find(|o| o.kind == CastModeKind::Flashback)
            .expect("Flashback offered");
        engine
            .apply(
                P0,
                PlayerAction::ChooseMode(usize::try_from(fb.index).unwrap()),
            )
            .unwrap();
    }
    lk::settle(&mut engine);

    assert_eq!(lk::life(&engine, P0), 28);
    assert_eq!(lk::zone_of(&engine, gy_card), Zone::Exile);
}
