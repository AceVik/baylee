//! From the Catacombs — {3}{B}{B} — Sorcery
//! A creature out of any graveyard, the initiative, and no way back.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("cc21b29f-2d1a-4769-9b65-f92bd2ca1cc8")
}

const MANA: [(ManaColor, u32); 2] = [(ManaColor::Black, 2), (ManaColor::Colorless, 3)];

/// "Put target creature card from a graveyard onto the battlefield under your
/// control with a corpse counter on it. You take the initiative. If that
/// creature would leave the battlefield, exile it instead of putting it
/// anywhere else."
#[test]
fn it_takes_a_creature_from_their_graveyard_and_exiles_it_later() {
    let giant = index::HILL_GIANT;
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[giant]);
    let dead = kit::into_graveyard(&mut e, P1, giant);
    kit::float(&mut e, P0, &MANA);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[dead], &[]);
    kit::resolve_with(&mut e, &[]);
    assert_eq!(on_battlefield(&e, P0, giant), Some(dead));
    let corpse = baylee_cards_dsl::counters::CORPSE;
    assert_eq!(counters_on(&e, dead, corpse), 1);
    assert_eq!(e.state().initiative, Some(P0));
    kill(&mut e, dead);
    assert_eq!(kit::zone_of(&e, dead), Zone::Exile);
}

/// "Escape—{3}{B}{B}, Exile five other cards from your graveyard."
#[test]
fn it_escapes_for_five_other_cards() {
    let giant = index::HILL_GIANT;
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[giant]);
    let dead = kit::into_graveyard(&mut e, P1, giant);
    let spell = kit::into_graveyard(&mut e, P0, card());
    seed_graveyard(&mut e, P0, 5);
    kit::float(&mut e, P0, &MANA);
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("priority expected, got {:?}", e.pending())
    };
    assert!(legal.castable.contains(&spell));
    e.apply(P0, PlayerAction::CastSpell { card: spell })
        .unwrap();
    for _ in 0..8 {
        match e.pending().clone() {
            Pending::ChooseCastMode { options, .. } => {
                let mode = usize::try_from(options[0].index).unwrap();
                e.apply(P0, PlayerAction::ChooseMode(mode)).unwrap();
            }
            Pending::ChooseTargets { .. } => kit::aim(&mut e, &[dead], &[]),
            Pending::ChooseCards { options, .. } => {
                assert!(!options.contains(&spell), "five other cards");
                kit::choose(&mut e, &options[..5]);
            }
            _ => break,
        }
    }
    kit::resolve_with(&mut e, &[]);
    assert_eq!(on_battlefield(&e, P0, giant), Some(dead));
    let exile = e.state().zones.list(ZoneLocation::Exile(P0));
    assert_eq!(exile.len(), 5);
}
