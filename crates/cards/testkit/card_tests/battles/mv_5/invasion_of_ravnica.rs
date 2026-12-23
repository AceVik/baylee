//! Invasion of Ravnica: spares what is exactly two colors, and its Paragon
//! rewards nothing else.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("78da7a38-0f08-4371-bda3-38f079f7724d")
}

/// "When this Siege enters, exile target nonland permanent an opponent controls
/// that isn't exactly two colors."
#[test]
fn it_exiles_anything_that_is_not_two_colored() {
    let (wolf, bears) = (index::WATCHWOLF, index::GRIZZLY_BEARS);
    let niv = index::NIV_MIZZET_PARUN;
    let theirs = [wolf, niv, bears, index::MEMNITE, index::FOREST];
    let mut e = kit::game_now(SEED, &[], &theirs, &[card()], &[]);
    let [one, none] = [bears, index::MEMNITE].map(|c| kit::obj(&e, P1, c));
    kit::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    let mut options = options;
    options.sort_unstable();
    let mut expected = vec![one, none];
    expected.sort_unstable();
    assert_eq!(options, expected, "one color and none, never two");
    kit::aim(&mut e, &[none], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, none), Zone::Exile);
    let siege = kit::obj(&e, P0, card());
    assert_eq!(counters_on(&e, siege, CounterKind::Defense), 4);
}

/// "Whenever you cast a spell that's exactly two colors, look at the top six
/// cards of your library. You may reveal a card that's exactly two colors from
/// among them and put it into your hand."
#[test]
fn the_paragon_finds_a_two_colored_card() {
    let (wolf, helix, bolt) = (
        index::WATCHWOLF,
        index::LIGHTNING_HELIX,
        index::LIGHTNING_BOLT,
    );
    let hand = [card(), wolf, helix, bolt, index::GRIZZLY_BEARS];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let siege = kit::obj(&e, P0, card());
    let def = baylee_cards::by_index(card()).unwrap();
    assert!(e.dev_state_mut(P0).unwrap().transform(siege, def, 1));
    e.refresh_offer();
    let found = kit::put_on_top(&mut e, P0, helix);
    kit::put_on_top(&mut e, P0, bolt);
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    kit::cast_at(&mut e, P0, index::GRIZZLY_BEARS, &[], &[]);
    let two = [(ManaColor::Green, 1), (ManaColor::White, 1)];
    kit::float(&mut e, P0, &two);
    cast_with_floating(&mut e, P0, wolf);
    let (_, offer) = kit::card_choice(&mut e);
    assert_eq!(offer, [found]);
    kit::choose(&mut e, &[found]);
    kit::settle(&mut e);
    assert_eq!(in_hand(&e, P0, helix), Some(found));
}
