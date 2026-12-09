//! Toxrill puts slime counters on opposing creatures, shrinks them, and turns their deaths into Slugs.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_cards_dsl::counters;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::{index, subtypes};
use baylee_engine::turn::Step;

fn size(engine: &Engine<RegistryLookup>, creature: ObjectId) -> (Option<i16>, Option<i16>) {
    let characteristics = engine.state().object(creature).unwrap().characteristics();
    (characteristics.power, characteristics.toughness)
}

#[test]
fn toxrill_marks_and_shrinks_opposing_creatures_and_draws_for_a_slug() {
    let toxrill = card_index("c71b2325-bde6-4364-a93b-8477ffeb25d8");
    let mut engine = lk::game_now(
        SEED,
        &[index::LLANOWAR_ELVES],
        &[
            index::ELITE_VANGUARD,
            index::GRIZZLY_BEARS,
            index::GRAY_OGRE,
        ],
        &[toxrill, index::LIGHTNING_BOLT, index::PLANAR_INCISION],
        &[],
    );
    let friendly = lk::obj(&engine, lk::P0, index::LLANOWAR_ELVES);
    let unmarked = lk::obj(&engine, lk::P1, index::GRAY_OGRE);
    let bear = lk::obj(&engine, lk::P1, index::GRIZZLY_BEARS);

    lk::float(
        &mut engine,
        lk::P0,
        &[(ManaColor::Black, 7), (ManaColor::Red, 1)],
    );
    lk::cast_at(&mut engine, lk::P0, toxrill, &[], &[]);
    let source = lk::obj(&engine, lk::P0, toxrill);
    lk::cast_at(&mut engine, lk::P0, index::LIGHTNING_BOLT, &[unmarked], &[]);
    assert!(in_graveyard(&engine, lk::P1, index::GRAY_OGRE).is_some());
    assert!(tokens_of(&engine, lk::P0).is_empty());

    pass_until(&mut engine, |e| e.state().turn.step == Step::End);
    lk::settle(&mut engine);
    assert!(in_graveyard(&engine, lk::P1, index::ELITE_VANGUARD).is_some());
    assert_eq!(counters_on(&engine, bear, counters::SLIME), 1);
    assert_eq!(size(&engine, bear), (Some(1), Some(1)));
    assert_eq!(counters_on(&engine, friendly, counters::SLIME), 0);
    assert_eq!(size(&engine, friendly), (Some(1), Some(1)));
    let tokens = tokens_of(&engine, lk::P0);
    assert_eq!(tokens.len(), 1);
    let slug = tokens[0];
    let slug_characteristics = engine.state().object(slug).unwrap().characteristics();
    assert!(
        slug_characteristics
            .subtypes
            .contains(subtypes::creature::SLUG)
    );
    assert_eq!(
        slug_characteristics.colors,
        ColorSet::from_slice(&[Color::Black])
    );
    assert_eq!(size(&engine, slug), (Some(1), Some(1)));

    let before = hand_size(&engine, lk::P0);
    lk::float(
        &mut engine,
        lk::P0,
        &[(ManaColor::Blue, 3), (ManaColor::Black, 1)],
    );
    activate(&mut engine, lk::P0, toxrill, 3);
    let Pending::ChooseCards {
        player,
        prompt,
        options,
        ..
    } = engine.pending().clone()
    else {
        panic!("the ability must ask which Slug pays its cost");
    };
    assert_eq!(player, lk::P0);
    assert_eq!(prompt, ChoicePrompt::CostSacrifice);
    assert_eq!(options.len(), 2);
    assert!(options.contains(&slug) && options.contains(&source));
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![slug],
            },
        )
        .unwrap();
    assert!(tokens_of(&engine, lk::P0).is_empty());
    assert_eq!(hand_size(&engine, lk::P0), before);
    lk::settle(&mut engine);
    assert_eq!(hand_size(&engine, lk::P0), before + 1);

    let previous = identity(&engine, bear);
    lk::cast_at(&mut engine, lk::P0, index::PLANAR_INCISION, &[bear], &[]);
    let returned = lk::obj(&engine, lk::P1, index::GRIZZLY_BEARS);
    assert_ne!(identity(&engine, returned), previous);
    assert_eq!(counters_on(&engine, returned, counters::SLIME), 0);
    assert_eq!(size(&engine, returned), (Some(3), Some(3)));

    pass_until(&mut engine, |e| {
        e.state().turn.step == Step::End && e.state().turn.active == lk::P1
    });
    lk::settle(&mut engine);
    assert_eq!(counters_on(&engine, returned, counters::SLIME), 1);
    assert_eq!(size(&engine, returned), (Some(2), Some(2)));
}

/// `COMPAT(rules_revision 1)`: below it the opposing creatures counted the
/// slime counters on Toxrill, which has none, so the marked ones kept their
/// size, as every record from before the fix was played.
#[test]
fn below_revision_1_toxrill_counts_the_slime_counters_on_itself() {
    let toxrill = card_index("c71b2325-bde6-4364-a93b-8477ffeb25d8");
    let mut engine = lk::game(
        SEED,
        &[index::LLANOWAR_ELVES],
        &[index::ELITE_VANGUARD, index::GRIZZLY_BEARS],
        &[toxrill],
        &[],
    );
    let bear = lk::obj(&engine, lk::P1, index::GRIZZLY_BEARS);
    let vanguard = lk::obj(&engine, lk::P1, index::ELITE_VANGUARD);
    lk::float(&mut engine, lk::P0, &[(ManaColor::Black, 7)]);
    lk::cast_at(&mut engine, lk::P0, toxrill, &[], &[]);

    pass_until(&mut engine, |e| e.state().turn.step == Step::End);
    lk::settle(&mut engine);
    assert_eq!(counters_on(&engine, bear, counters::SLIME), 1);
    assert_eq!(size(&engine, bear), (Some(2), Some(2)));
    assert_eq!(counters_on(&engine, vanguard, counters::SLIME), 1);
    assert!(in_graveyard(&engine, lk::P1, index::ELITE_VANGUARD).is_none());
}
