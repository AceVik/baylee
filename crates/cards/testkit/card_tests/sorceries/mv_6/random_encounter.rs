#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn none_of_the_four_mimics_can_copy_one_that_was_milled_with_it() {
    let spell = index::RANDOM_ENCOUNTER;
    let mut e = Duel::new(SEED, index::GLASSPOOL_MIMIC)
        .at_revision(RULES_REVISION)
        .hand(0, &[spell])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    lk::float(&mut e, P0, &[(ManaColor::Red, 6)]);
    lk::cast_until_asked(&mut e, P0, spell);
    while let Pending::ChooseCards {
        prompt: ChoicePrompt::EntryOrder,
        options,
        ..
    } = e.pending().clone()
    {
        lk::choose(&mut e, &[options[0]]);
        lk::go_on(&mut e);
    }
    assert!(!matches!(e.pending(), Pending::ChooseTargets { .. }));
    lk::settle(&mut e);
    assert!(on_battlefield(&e, P0, index::GLASSPOOL_MIMIC).is_none());
    assert!(in_graveyard(&e, P0, index::GLASSPOOL_MIMIC).is_some());
}
