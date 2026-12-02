//! `cards/2005/src/bok/hundred_talon_strike.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "fbfaf009-8276-4687-a3db-5a71dc13f174"
fn hundred_talon_strike() -> CardIndex {
    card_index("fbfaf009-8276-4687-a3db-5a71dc13f174")
}

/// Hundred-Talon Strike ({W}): gives target creature +1/+0 and first strike
/// until end of turn.
#[test]
fn hundred_talon_strike_pumps_and_grants_first_strike_until_eot() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[],
        &[hundred_talon_strike()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);

    lk::float(&mut engine, P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut engine, P0, hundred_talon_strike(), &[bears], &[]);

    assert_eq!(pt(&engine, bears), (3, 2));
    assert!(keywords(&engine, bears).contains(KeywordSet::FIRST_STRIKE));

    reach_their_main_phase(&mut engine, P1);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert!(!keywords(&engine, bears).contains(KeywordSet::FIRST_STRIKE));
}

/// Splice onto Arcane—Tap an untapped white creature you control: splices onto
/// Unnatural Speed by tapping only an eligible white creature, adding +1/+0 and
/// first strike while keeping Hundred-Talon Strike in hand.
#[test]
fn hundred_talon_strike_splices_by_tapping_white_creature() {
    let mut engine = lk::game(
        SEED,
        &[index::SAVANNAH_LIONS, index::GRIZZLY_BEARS],
        &[],
        &[hundred_talon_strike(), index::UNNATURAL_SPEED],
        &[],
    );
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let strike = in_hand(&engine, P0, hundred_talon_strike()).expect("Strike in hand");

    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    splice_onto_arcane(&mut engine, P0, index::UNNATURAL_SPEED, strike);
    // Base target (Unnatural Speed) then spliced target (Hundred-Talon Strike).
    lk::aim(&mut engine, &[bears], &[]);
    lk::aim(&mut engine, &[bears], &[]);

    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!(
            "expected white creature tap cost, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(
        options,
        vec![lions],
        "only the untapped white creature qualifies"
    );
    choose_objects(&mut engine, &[lions]);
    lk::settle(&mut engine);

    assert!(
        is_tapped(&engine, lions),
        "Savannah Lions tapped for splice cost"
    );
    assert_eq!(lk::zone_of(&engine, strike), Zone::Hand);
    assert_eq!(pt(&engine, bears), (3, 2));
    assert!(keywords(&engine, bears).contains(KeywordSet::HASTE));
    assert!(keywords(&engine, bears).contains(KeywordSet::FIRST_STRIKE));
}
