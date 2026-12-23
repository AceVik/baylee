//! Sigurd, Jarl of Ravensthorpe: lore counters put on or taken off a Saga,
//! and what each one put on is worth.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("eedd74c4-42d1-41ba-9051-dc518e45ebbb")
}

/// Boasts at History of Benalia with one of the two choices; the lore
/// counters before and after, and the size of Grizzly Bears.
#[track_caller]
fn boast(choice: usize) -> (u16, u16, (i16, i16)) {
    let (bears, history) = (index::GRIZZLY_BEARS, index::HISTORY_OF_BENALIA);
    let mut e = kit::game_at_with(
        baylee_core::preset::RULES_REVISION,
        SEED,
        &[card(), bears, history],
        &[],
        &[],
        &[],
        // The Saga's own counter at the start of the main phase is one that
        // its controller puts there (CR 715.3c).
        |e| kit::aim(e, &[], &[]),
    );
    kit::settle(&mut e);
    let (sigurd, mine) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, bears));
    let saga = kit::obj(&e, P0, history);
    let before = counters_on(&e, saga, CounterKind::Lore);
    strike(&mut e, &[sigurd]);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
    activate(&mut e, P0, card(), 0);
    kit::aim(&mut e, &[saga], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    let Pending::ChooseCastMode { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options.len(), 2);
    let picked = usize::try_from(options[choice].index).unwrap();
    e.apply(P0, PlayerAction::ChooseMode(picked)).unwrap();
    kit::resolve_with(&mut e, &[mine]);
    let after = counters_on(&e, saga, CounterKind::Lore);
    (before, after, pt(&e, mine))
}

/// "Put a lore counter on target Saga you control or remove one from it." and
/// "Whenever you put a lore counter on a Saga you control, put a +1/+1
/// counter on up to one other target creature."
#[test]
fn only_a_counter_put_on_is_rewarded() {
    assert_eq!(boast(0), (1, 2, (3, 3)));
    assert_eq!(boast(1), (1, 0, (2, 2)));
}

/// Attacks with these creatures. Nothing can block, so no block is asked for.
#[track_caller]
fn strike(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = kit::attackers_offered(e);
    assert!(attackers.iter().all(|a| able.contains(a)));
    let attackers = attackers
        .iter()
        .map(|a| (*a, Defender::Player(P1)))
        .collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}
