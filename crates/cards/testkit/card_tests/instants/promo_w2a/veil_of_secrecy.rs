//! `cards/2005/src/bok/veil_of_secrecy.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "abfde51c-dfe7-4382-8aa2-f0a7ac1b7048"
fn veil_of_secrecy() -> CardIndex {
    card_index("abfde51c-dfe7-4382-8aa2-f0a7ac1b7048")
}

/// Veil of Secrecy ({1}{U}): grants target creature shroud and unblockability
/// until end of turn, reverting at cleanup.
#[test]
fn veil_of_secrecy_grants_shroud_and_unblockable_until_eot() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[veil_of_secrecy(), index::SHOCK],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 1)],
    );
    lk::cast_at(&mut engine, P0, veil_of_secrecy(), &[bears], &[]);

    assert!(keywords(&engine, bears).contains(KeywordSet::SHROUD));

    // Shroud stops Shock from targeting Grizzly Bears.
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P0, index::SHOCK);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Shock target choice, got {:?}", engine.pending());
    };
    assert!(!options.contains(&bears), "shroud prevents targeting Bears");
    lk::aim(&mut engine, &[giant], &[]);
    lk::settle(&mut engine);

    // Unblockable stops Hill Giant from blocking Grizzly Bears in combat.
    let blocks = lk::attack(&mut engine, &[bears]);
    assert!(
        !lk::may_block(&blocks, giant, bears),
        "Veil of Secrecy makes Grizzly Bears unblockable this turn"
    );
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
    assert_eq!(lk::life(&engine, P1), 18);

    // Both effects wear off on the next turn.
    reach_their_main_phase(&mut engine, P1);
    assert!(!keywords(&engine, bears).contains(KeywordSet::SHROUD));
}

/// Splice onto Arcane—Return a blue creature you control to its owner's hand:
/// bounces only an eligible blue creature (not green ones), grants shroud and
/// unblockable alongside haste, and keeps Veil of Secrecy in hand.
#[test]
fn veil_of_secrecy_splices_by_bouncing_blue_creature() {
    let mut engine = lk::game(
        SEED,
        &[index::PRODIGAL_SORCERER, index::GRIZZLY_BEARS],
        &[],
        &[veil_of_secrecy(), index::UNNATURAL_SPEED],
        &[],
    );
    let sorcerer = lk::obj(&engine, P0, index::PRODIGAL_SORCERER);
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let veil = in_hand(&engine, P0, veil_of_secrecy()).expect("Veil in hand");

    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    splice_onto_arcane(&mut engine, P0, index::UNNATURAL_SPEED, veil);
    lk::aim(&mut engine, &[bears], &[]);
    lk::aim(&mut engine, &[bears], &[]);

    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!(
            "expected blue creature bounce cost, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(
        options,
        vec![sorcerer],
        "only the controlled blue creature can pay the splice cost"
    );
    choose_objects(&mut engine, &[sorcerer]);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, sorcerer), Zone::Hand);
    assert_eq!(lk::zone_of(&engine, veil), Zone::Hand);
    assert!(keywords(&engine, bears).contains(KeywordSet::HASTE));
    assert!(keywords(&engine, bears).contains(KeywordSet::SHROUD));
    assert!(keywords(&engine, bears).contains(KeywordSet::UNBLOCKABLE));
}
