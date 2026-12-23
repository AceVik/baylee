//! Mimic Vat: it holds the last creature card that died and copies it for a
//! turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("6ebdc9f3-6b23-4716-8011-48f00d7e30c8")
}

/// "Whenever a nontoken creature dies, you may exile that card. If you do,
/// return each other card exiled with this artifact to its owner's graveyard."
#[test]
fn a_new_card_sends_the_old_one_to_its_graveyard() {
    let (bears, ogre, giant) = (index::GRIZZLY_BEARS, index::GRAY_OGRE, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[card(), bears], &[ogre, giant], &[], &[]);
    let first = kit::obj(&e, P0, bears);
    let (second, third) = (kit::obj(&e, P1, ogre), kit::obj(&e, P1, giant));
    kill(&mut e, first);
    assert_eq!(kit::zone_of(&e, first), Zone::Exile);
    kill(&mut e, second);
    assert_eq!(
        kit::zone_of(&e, second),
        Zone::Exile,
        "whoever's creature it was"
    );
    assert_eq!(kit::zone_of(&e, first), Zone::Graveyard);

    // Declined: the card stays in the graveyard and nothing else moves.
    let state = e.dev_state_mut(P0).expect("the harness may set up");
    baylee_engine::sba::destroy(state, third);
    kit::pass_once(&mut e);
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, false);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, third), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, second), Zone::Exile);
}

/// "{3}, {T}: Create a token that's a copy of a card exiled with this
/// artifact. It gains haste. Exile it at the beginning of the next end step."
#[test]
fn the_copy_has_haste_and_is_exiled_at_the_end_step() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card(), bears], &[], &[], &[]);
    let held = kit::obj(&e, P0, bears);
    kill(&mut e, held);
    kit::next_main(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Green, 3)]);
    activate(&mut e, P0, card(), 1);
    assert_eq!(kit::card_choice(&mut e), (P0, vec![held]));
    kit::choose(&mut e, &[held]);
    kit::settle(&mut e);
    let tokens = tokens_of(&e, P0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&e, tokens[0]), (2, 2));
    assert!(keywords(&e, tokens[0]).contains(KeywordSet::HASTE));
    assert!(
        kit::attackers_offered(&mut e).contains(&tokens[0]),
        "it may attack at once"
    );
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert!(tokens_of(&e, P0).is_empty());
    assert_eq!(kit::zone_of(&e, held), Zone::Exile, "the card stays");
}
