//! Portcullis: two are inside, the third waits outside until the gate falls.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("6230c179-0263-4fa4-b0ff-f2cb621de147")
}

/// "Whenever a creature enters, if there are two or more other creatures on the battlefield, exile
/// that creature. Return that card to the battlefield under its owner's control when this artifact
/// leaves the battlefield."
#[test]
fn the_third_creature_waits_in_exile_for_the_gate_to_go() {
    let (bears, giant, disenchant) = (index::GRIZZLY_BEARS, index::HILL_GIANT, index::DISENCHANT);
    let mine = [card(), giant];
    let mut e = kit::game_now(SEED, &mine, &[], &[bears, gray_ogre(), disenchant], &[]);
    let gate = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Green, 2), (ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, bears, &[], &[]);
    assert!(
        on_battlefield(&e, P0, bears).is_some(),
        "one other is not two"
    );

    let ogre = in_hand(&e, P0, gray_ogre()).unwrap();
    kit::cast_at(&mut e, P0, gray_ogre(), &[], &[]);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Exile);

    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    kit::cast_at(&mut e, P0, disenchant, &[gate], &[]);
    assert_eq!(kit::zone_of(&e, gate), Zone::Graveyard);
    assert!(on_battlefield(&e, P0, gray_ogre()).is_some());
}

/// "Return that card": a creature that left before the ability resolved was never exiled, so the
/// gate remembers nobody, and a gate that is exiled stays there.
#[test]
fn a_creature_that_slipped_away_leaves_nothing_to_return() {
    let (bears, giant, light) = (
        index::GRIZZLY_BEARS,
        index::HILL_GIANT,
        index::ALTAR_S_LIGHT,
    );
    let mine = [card(), giant, bears];
    let hand = [gray_ogre(), index::UNSUMMON, light];
    let mut e = kit::game_now(SEED, &mine, &[bears], &hand, &[]);
    let gate = kit::obj(&e, P0, card());
    let ogre = in_hand(&e, P0, gray_ogre()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Red, 3), (ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, gray_ogre());
    pass_until(&mut e, |e| kit::zone_of(e, ogre) == Zone::Battlefield);
    kit::cast_at(&mut e, P0, index::UNSUMMON, &[ogre], &[]);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Hand);

    kit::float(&mut e, P0, &[(ManaColor::White, 4)]);
    kit::cast_at(&mut e, P0, light, &[gate], &[]);
    assert_eq!(kit::zone_of(&e, gate), Zone::Exile);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Hand);
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
