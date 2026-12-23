//! Spectra Ward: +2/+2 and protection from each color, which takes no Aura
//! off the creature.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("effb99e6-db1b-4ada-879d-431d9d13d4b7")
}

#[test]
fn auras_stay_and_colored_spells_cannot_aim() {
    let hand = [
        card(),
        index::HOLY_STRENGTH,
        index::GIANT_GROWTH,
        index::UNSUMMON,
    ];
    let mut e = kit::game_now(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &hand,
        &[],
    );
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::White, 6)]);
    kit::cast_at(&mut e, P0, index::HOLY_STRENGTH, &[bears], &[]);
    kit::cast_at(&mut e, P0, card(), &[bears], &[]);
    assert_eq!(pt(&e, bears), (5, 6), "both Auras stay");
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut e, P0, index::GIANT_GROWTH);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is owed, got {:?}", e.pending());
    };
    assert_eq!(options.as_slice(), &[giant]);
    kit::aim(&mut e, &[giant], &[]);
    kit::settle(&mut e);
    let offer = kit::attack(&mut e, &[bears]);
    assert!(!kit::may_block(&offer, giant, bears));
}
