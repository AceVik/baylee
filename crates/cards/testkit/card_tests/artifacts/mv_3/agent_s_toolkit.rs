//! Agent's Toolkit — {1}{G}{U} — Artifact — Clue
//! Four different counters, handed to four creatures one by one.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a87abe7a-fee9-45fd-b3d8-896e43ed6b3c")
}

const KINDS: [CounterKind; 4] = [
    CounterKind::P1P1,
    CounterKind::Flying,
    CounterKind::Deathtouch,
    CounterKind::Shield,
];

/// "This artifact enters with a +1/+1 counter, a flying counter, a deathtouch
/// counter, and a shield counter on it. Whenever a creature you control enters,
/// you may move a counter from this artifact onto that creature."
#[test]
fn a_counter_of_your_choice_moves_onto_each_new_creature() {
    let (memnite, sable) = (index::MEMNITE, index::BRONZE_SABLE);
    let hand = [card(), memnite, sable];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let mana = [
        (ManaColor::Green, 1),
        (ManaColor::Blue, 1),
        (ManaColor::Colorless, 1),
    ];
    kit::float(&mut e, P0, &mana);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let toolkit = kit::obj(&e, P0, card());
    assert_eq!(KINDS.map(|k| counters_on(&e, toolkit, k)), [1; 4]);

    cast_with_floating(&mut e, P0, memnite);
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, true);
    let Pending::ChooseCastMode { options, .. } = e.pending().clone() else {
        panic!("a counter was to be chosen, got {:?}", e.pending())
    };
    assert_eq!(options.len(), 4);
    let flying = baylee_engine::choice::CastModeKind::Counter(CounterKind::Flying);
    let way = options.iter().find(|o| o.kind == flying).unwrap();
    let mode = usize::try_from(way.index).unwrap();
    e.apply(P0, PlayerAction::ChooseMode(mode)).unwrap();
    kit::settle(&mut e);
    let first = kit::obj(&e, P0, memnite);
    assert!(keywords(&e, first).contains(KeywordSet::FLYING));
    assert_eq!(KINDS.map(|k| counters_on(&e, toolkit, k)), [1, 0, 1, 1]);

    kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
    cast_with_floating(&mut e, P0, sable);
    kit::until_asked(&mut e);
    kit::yes_no(&mut e, false);
    kit::settle(&mut e);
    assert_eq!(KINDS.map(|k| counters_on(&e, toolkit, k)), [1, 0, 1, 1]);
}

/// "{2}, Sacrifice this artifact: Draw a card."
#[test]
fn it_is_a_clue() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let (toolkit, held) = (kit::obj(&e, P0, card()), kit::cards_in_hand(&e, P0));
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    assert_eq!(kit::zone_of(&e, toolkit), Zone::Graveyard);
    assert_eq!(kit::cards_in_hand(&e, P0), held + 1);
}
