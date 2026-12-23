//! Skizzik Surger: its echo is two sacrificed lands.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ded349de-0599-4744-ad3e-aec95caf9f99")
}

/// The Surger cast with these lands under player 0, then the next upkeep:
/// answers a question about the lands with all of them or none.
fn after_its_echo(lands: usize, pay: bool) -> (Engine<RegistryLookup>, bool) {
    let mountain = index::MOUNTAIN;
    let mut e = kit::game_now(SEED, &vec![mountain; lands], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 6)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let surger = kit::obj(&e, P0, card());
    let turn = e.state().turn.number;
    let there = |e: &Engine<RegistryLookup>| {
        e.state().turn.number == turn + 2
            && e.state().turn.phase == baylee_engine::turn::Phase::FirstMain
    };
    while !there(&e) {
        pass_until(&mut e, |e| {
            there(e)
                || matches!(
                    e.pending(),
                    Pending::YesNo { .. } | Pending::ChooseCards { .. }
                )
        });
        match e.pending().clone() {
            Pending::YesNo { .. } => kit::yes_no(&mut e, pay),
            Pending::ChooseCards { options, .. } => {
                let paid = if pay { options[..2].to_vec() } else { vec![] };
                kit::choose(&mut e, &paid);
            }
            _ => {}
        }
    }
    let lives = kit::zone_of(&e, surger) == Zone::Battlefield;
    (e, lives)
}

/// "Echo—Sacrifice two lands."
#[test]
fn two_lands_keep_it_and_one_is_too_few() {
    let mountain = index::MOUNTAIN;
    let (e, lives) = after_its_echo(3, true);
    assert!(lives);
    assert_eq!(all_on_battlefield(&e, P0, mountain).len(), 1);

    let (e, lives) = after_its_echo(3, false);
    assert!(!lives);
    assert_eq!(all_on_battlefield(&e, P0, mountain).len(), 3);

    let (e, lives) = after_its_echo(1, true);
    assert!(!lives, "two are owed");
    assert_eq!(all_on_battlefield(&e, P0, mountain).len(), 1);
}
