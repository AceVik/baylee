//! `cards/creatures/mv_2/rootwater_thief.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn rootwater_thief() -> CardIndex {
    card_index("68abaca6-a86a-46e3-b5b8-9860bb6425d2")
}

/// The Thief connects with player 1, whose library holds one Air Elemental.
/// Stops in the combat damage step, before the trigger (if any) resolves.
fn connect(revision: u16) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = lk::game_at(
        revision,
        SEED,
        &[rootwater_thief()],
        &[],
        &[],
        &[index::AIR_ELEMENTAL],
    );
    let prize = lk::put_on_top(&mut e, lk::P1, index::AIR_ELEMENTAL);
    let thief = lk::obj(&e, lk::P0, rootwater_thief());
    lk::attack(&mut e, &[thief]);
    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::Priority { .. }) && lk::life(e, lk::P1) == 19
    });
    (e, prize)
}

/// "Whenever this creature deals combat damage to a player, you may pay {2}.
/// If you do, search that player's library for a card and exile it, then the
/// player shuffles." The Thief's controller searches and picks.
#[test]
fn rootwater_thief_exiles_a_card_of_the_damaged_players_library() {
    let (mut e, prize) = connect(RULES_REVISION);
    let (mine, theirs) = (library_size(&e, lk::P0), library_size(&e, lk::P1));
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    assert_eq!(lk::until_asked(&mut e), lk::P0);
    lk::yes_no(&mut e, true);
    assert_eq!(lk::pool_total(&e, lk::P0), 1, "{{2}}");
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("the search was expected, got {:?}", e.pending());
    };
    assert_eq!(
        (player, options.len()),
        (lk::P0, theirs),
        "any card of theirs"
    );
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![prize],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, prize), Zone::Exile);
    assert_eq!(library_size(&e, lk::P1), theirs - 1);
    assert_eq!(library_size(&e, lk::P0), mine);
}

/// Not paid, nothing is searched. Below revision 6 nothing was asked.
#[test]
fn rootwater_thief_takes_nothing_when_the_mana_is_kept() {
    let (mut e, prize) = connect(RULES_REVISION);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    lk::until_asked(&mut e);
    lk::yes_no(&mut e, false);
    lk::through_combat(&mut e);
    assert_eq!(lk::zone_of(&e, prize), Zone::Library);

    let (mut e, prize) = connect(5);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
    assert!(stack_is_empty(&e));
    lk::through_combat(&mut e);
    assert_eq!(lk::zone_of(&e, prize), Zone::Library);
}

/// "{U}: This creature gains flying until end of turn."
#[test]
fn rootwater_thief_flies_for_a_turn() {
    let mut e = lk::game_now(SEED, &[rootwater_thief()], &[], &[], &[]);
    let thief = lk::obj(&e, lk::P0, rootwater_thief());
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    lk::use_ability(&mut e, lk::P0, rootwater_thief(), 0, &[], &[]);
    assert!(keywords(&e, thief).contains(KeywordSet::FLYING));
    reach_their_main_phase(&mut e, lk::P1);
    assert!(!keywords(&e, thief).contains(KeywordSet::FLYING));
}
