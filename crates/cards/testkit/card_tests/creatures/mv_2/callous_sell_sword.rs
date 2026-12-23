//! Callous Sell-Sword // Burn Together — {1}{B} — Creature — Human Soldier (2/2)
//! The creature the Adventure cost is the one it is paid for.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0e7405e3-e9e6-4213-a73f-e0c01a7d6721")
}

/// Takes the Adventure's side if the engine asks which one is cast.
fn as_the_adventure(e: &mut Engine<RegistryLookup>) {
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        let slot = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Face(1)))
            .expect("the Adventure is offered");
        e.apply(P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
}

/// "Target creature you control deals damage equal to its power to any other
/// target. Then sacrifice it.", and then "This creature enters with a +1/+1
/// counter on it for each creature that died under your control this turn." The
/// opponent's creature died this turn too and counts for nothing.
#[test]
fn it_counts_the_creatures_that_died_on_your_side() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[giant], &[bears], &[card()], &[]);
    let (giant, bears) = (kit::obj(&e, P0, giant), kit::obj(&e, P1, bears));
    let sword = in_hand(&e, P0, card()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, card());
    as_the_adventure(&mut e);
    kit::aim(&mut e, &[giant], &[]);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("the damage wants its target, got {:?}", e.pending());
    };
    assert!(!options.contains(&giant), "any other target");
    kit::aim(&mut e, &[bears], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, giant), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, sword), Zone::Exile);

    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 1)],
    );
    e.apply(P0, PlayerAction::CastSpell { card: sword })
        .unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, sword), Zone::Battlefield);
    assert_eq!(counters_on(&e, sword, CounterKind::P1P1), 1);
}
