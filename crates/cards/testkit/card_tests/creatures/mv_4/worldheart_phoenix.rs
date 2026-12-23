//! Worldheart Phoenix: for all five colors it comes out of the graveyard with
//! two counters.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("67c50af9-bb8e-40b6-8b25-c209784b6865")
}

const FIVE_COLORS: [(ManaColor, u32); 5] = [
    (ManaColor::White, 1),
    (ManaColor::Blue, 1),
    (ManaColor::Black, 1),
    (ManaColor::Red, 1),
    (ManaColor::Green, 1),
];

/// Answers how to cast it where that is asked: there is one way.
#[track_caller]
fn the_only_way(e: &mut Engine<RegistryLookup>) {
    if let Pending::ChooseCastMode {
        player, options, ..
    } = e.pending().clone()
    {
        assert_eq!(options.len(), 1, "{options:?}");
        let way = usize::try_from(options[0].index).unwrap();
        e.apply(player, PlayerAction::ChooseMode(way)).unwrap();
    }
}

/// "You may cast this card from your graveyard by paying {W}{U}{B}{R}{G}
/// rather than paying its mana cost. If you do, it enters with two +1/+1
/// counters on it."
#[test]
fn all_five_colors_bring_it_back_larger() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let phoenix = kit::into_graveyard(&mut e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    assert!(
        !priority_offer(&e).castable.contains(&phoenix),
        "not for its mana cost"
    );
    let state = e.dev_state_mut(P0).expect("the harness may set up");
    state.players[0].mana_pool = baylee_core::mana::ManaPool::new();
    kit::float(&mut e, P0, &FIVE_COLORS);
    assert!(priority_offer(&e).castable.contains(&phoenix));
    e.apply(P0, PlayerAction::CastSpell { card: phoenix })
        .unwrap();
    the_only_way(&mut e);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, phoenix), Zone::Battlefield);
    assert_eq!(kit::pool_total(&e, P0), 0);
    assert_eq!(counters_on(&e, phoenix, CounterKind::P1P1), 2);
    assert_eq!(pt(&e, phoenix), (4, 4));
}

/// Cast from the hand it is a 2/2.
#[test]
fn from_the_hand_it_enters_without_counters() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut e, P0, card());
    kit::settle(&mut e);
    let phoenix = kit::obj(&e, P0, card());
    assert_eq!(pt(&e, phoenix), (2, 2));
}
