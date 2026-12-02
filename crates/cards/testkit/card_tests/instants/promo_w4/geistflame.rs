//! `cards/instants/mv_1/geistflame.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "2f01c3d9-e0fc-4cdf-b4db-daeb8bb24bc3"
fn geistflame() -> CardIndex {
    card_index("2f01c3d9-e0fc-4cdf-b4db-daeb8bb24bc3")
}

/// Geistflame (`{R}`, Flashback `{3}{R}`): deals 1 damage to any target from
/// hand, and again via Flashback from the graveyard before exiling itself.
#[test]
fn geistflame_pings_from_hand_and_kills_1_1_via_flashback() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::LLANOWAR_ELVES],
        &[geistflame()],
        &[],
    );
    let elf = lk::obj(&engine, P1, index::LLANOWAR_ELVES);

    // Cast from hand targeting P1 (20 -> 19).
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, P0, geistflame(), &[], &[P1]);
    assert_eq!(lk::life(&engine, P1), 19);

    // Flashback ({3}{R}) targeting P1's 1/1 Llanowar Elves -> kills Elf & exiles Geistflame.
    let gy_card = in_graveyard(&engine, P0, geistflame()).expect("in graveyard");
    lk::float(&mut engine, P0, &[(ManaColor::Red, 4)]);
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
    lk::aim(&mut engine, &[elf], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, elf), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, gy_card), Zone::Exile);
}
