//! `cards/instants/mv_2/feeling_of_dread.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "269208e1-353c-4334-941a-2177f6665fba"
fn feeling_of_dread() -> CardIndex {
    card_index("269208e1-353c-4334-941a-2177f6665fba")
}

/// Feeling of Dread (`{1}{W}`, Flashback `{1}{U}`): taps up to two target
/// creatures from hand and again from the graveyard via Flashback, exiling
/// itself afterwards.
#[test]
fn feeling_of_dread_taps_up_to_two_from_hand_and_via_flashback() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT, index::SERRA_ANGEL],
        &[feeling_of_dread()],
        &[],
    );
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);
    let angel = lk::obj(&engine, P1, index::SERRA_ANGEL);

    // Cast from hand targeting two creatures.
    lk::float(&mut engine, P0, &[(ManaColor::White, 2)]);
    lk::cast_at(&mut engine, P0, feeling_of_dread(), &[bears, giant], &[]);
    assert!(lk::tapped(&engine, bears));
    assert!(lk::tapped(&engine, giant));
    assert!(!lk::tapped(&engine, angel));

    // Flashback ({1}{U}) targeting one creature (up to two) -> exiles itself.
    let gy_card = in_graveyard(&engine, P0, feeling_of_dread()).expect("in graveyard");
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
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
    lk::aim(&mut engine, &[angel], &[]);
    lk::settle(&mut engine);

    assert!(lk::tapped(&engine, angel));
    assert_eq!(lk::zone_of(&engine, gy_card), Zone::Exile);
}
