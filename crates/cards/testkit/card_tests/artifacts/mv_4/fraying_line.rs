//! Fraying Line — {4} — Artifact
//! Whoever stops paying lets go of everyone without a rope.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::partials_w1b_kit::drive;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b69d2bd6-3e99-4c51-89af-0acedd48739e")
}

const ROPE: CounterKind = baylee_cards_dsl::counters::ROPE;

/// Casts it and ties the rope to `card`.
#[track_caller]
fn tied(mine: &[CardIndex], theirs: &[CardIndex], held: CardIndex) -> Engine<RegistryLookup> {
    let mut e = kit::game_now(SEED, mine, theirs, &[card()], &[]);
    let first = kit::obj(&e, P0, held);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 4)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[first], &[]);
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, first, ROPE), 1);
    e
}

/// "At the beginning of each player's upkeep, that player may pay {2}. If they
/// do, they put a rope counter on a creature they control."
#[test]
fn the_player_whose_upkeep_it_is_pays_for_a_rope() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut e = tied(&[bears], &[giant], bears);
    let theirs = kit::obj(&e, P1, giant);
    kit::to_step(&mut e, P1, Step::Upkeep);
    kit::float(&mut e, P1, &[(ManaColor::Colorless, 2)]);
    drive(&mut e, stack_is_empty, |_, pending| match pending {
        Pending::YesNo { player, .. } => {
            assert_eq!(*player, P1);
            Some(PlayerAction::YesNo(true))
        }
        Pending::ChooseCards {
            player, options, ..
        } => {
            assert_eq!((*player, options.as_slice()), (P1, [theirs].as_slice()));
            Some(PlayerAction::ChooseObjects {
                objects: vec![theirs],
            })
        }
        _ => None,
    });
    assert_eq!(kit::pool_total(&e, P1), 0);
    assert_eq!(counters_on(&e, theirs, ROPE), 1);
    kit::obj(&e, P0, card());
}

/// "Otherwise, exile this artifact and each creature without a rope counter on
/// it, then remove all rope counters from all creatures."
#[test]
fn an_unpaid_upkeep_exiles_the_artifact_and_everyone_unroped() {
    let (bears, giant, wurm) = (index::GRIZZLY_BEARS, index::HILL_GIANT, index::CRAW_WURM);
    let mut e = tied(&[bears, wurm], &[giant], bears);
    let line = kit::obj(&e, P0, card());
    let [roped, loose] = [bears, wurm].map(|c| kit::obj(&e, P0, c));
    let theirs = kit::obj(&e, P1, giant);
    kit::to_step(&mut e, P1, Step::Upkeep);
    drive(&mut e, stack_is_empty, |_, pending| match pending {
        Pending::YesNo { player, .. } => {
            assert_eq!(*player, P1);
            Some(PlayerAction::YesNo(false))
        }
        _ => None,
    });
    for gone in [line, loose, theirs] {
        assert_eq!(kit::zone_of(&e, gone), Zone::Exile);
    }
    assert_eq!(kit::zone_of(&e, roped), Zone::Battlefield);
    assert_eq!(counters_on(&e, roped, ROPE), 0);
}
