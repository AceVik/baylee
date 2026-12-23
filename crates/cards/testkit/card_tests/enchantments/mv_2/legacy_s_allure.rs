//! Legacy's Allure: as strong a creature as it has treasure counters.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("106ca7bd-6dad-43fe-af58-8667ebddb2eb")
}

/// With two counters the Bears come and the Giant is no target; Giant Growth
/// in answer makes the Bears too strong, though the enchantment is gone.
#[test]
fn it_takes_what_its_counters_are_worth() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    for grown in [false, true] {
        let growth = [index::GIANT_GROWTH];
        let mut e = kit::game_now(SEED, &[card()], &[bears, giant], &[], &growth);
        let own = kit::obj(&e, P0, card());
        kit::set_counters(&mut e, own, baylee_cards_dsl::counters::TREASURE, 2);
        let target = kit::obj(&e, P1, bears);
        activate(&mut e, P0, card(), 0);
        if let Pending::ChooseTargets { options, .. } = e.pending().clone() {
            assert_eq!(options, vec![target]);
            kit::aim(&mut e, &[target], &[]);
        }
        assert_eq!(kit::zone_of(&e, own), Zone::Graveyard, "sacrificed");
        if grown {
            kit::pass_once(&mut e);
            cast_with_floating(&mut e, P1, index::GIANT_GROWTH);
            kit::aim(&mut e, &[target], &[]);
        }
        kit::settle(&mut e);
        assert_eq!(kit::obj(&e, if grown { P1 } else { P0 }, bears), target);
    }
}

/// "At the beginning of your upkeep, you may put a treasure counter on this
/// enchantment."
#[test]
fn a_counter_each_upkeep() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let own = kit::obj(&e, P0, card());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    kit::yes_no(&mut e, true);
    let on = counters_on(&e, own, baylee_cards_dsl::counters::TREASURE);
    assert_eq!((e.state().turn.active, on), (P0, 1));
}
