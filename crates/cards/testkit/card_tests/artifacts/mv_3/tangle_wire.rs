//! Tangle Wire: four fade counters tap four permanents of the upkeep's player.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c4ea0931-43e0-4214-9e0b-213eee3a7e69")
}

/// "At the beginning of each player's upkeep, that player taps an untapped artifact, creature, or
/// land they control for each fade counter on this artifact."
#[test]
fn the_player_taps_one_permanent_for_each_fade_counter() {
    let theirs = [
        index::CASTLE,
        index::GRIZZLY_BEARS,
        swamp(),
        swamp(),
        swamp(),
        swamp(),
    ];
    let mut e = kit::game_now(SEED, &[], &theirs, &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 3)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);

    let (asked, options) = kit::card_choice(&mut e);
    assert_eq!(asked, P1);
    let Pending::ChooseCards { min, max, .. } = *e.pending() else {
        unreachable!()
    };
    assert_eq!((min, max), (4, 4));
    let castle = kit::obj(&e, P1, index::CASTLE);
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    let swamps = all_on_battlefield(&e, P1, swamp());
    assert!(!options.contains(&castle), "an enchantment is not offered");
    assert_eq!(options.len(), 5);
    kit::choose(&mut e, &[bears, swamps[0], swamps[1], swamps[2]]);
    kit::settle(&mut e);
    assert!(kit::tapped(&e, bears));
    assert!(swamps[..3].iter().all(|land| kit::tapped(&e, *land)));
    assert!(!kit::tapped(&e, swamps[3]));
}

/// With fewer untapped permanents than counters, that player taps what there is.
#[test]
fn too_few_permanents_are_all_tapped() {
    let mut e = kit::game_now(SEED, &[], &[swamp(), swamp()], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 3)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let (asked, options) = kit::card_choice(&mut e);
    assert_eq!((asked, options.len()), (P1, 2));
    kit::choose(&mut e, &options);
    kit::settle(&mut e);
    assert!(options.iter().all(|land| kit::tapped(&e, *land)));
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    let mut e = kit::game_at(5, SEED, &[card()], &[swamp()], &[], &[]);
    kit::next_main(&mut e, P1);
    assert!(!kit::tapped(&e, kit::obj(&e, P1, swamp())));
}

/// Passes on until `pred` holds, taking the first cards wherever some must be
/// named (the Wire's own taps, a discard at cleanup).
#[track_caller]
fn walk(e: &mut Engine<RegistryLookup>, pred: impl Fn(&Engine<RegistryLookup>) -> bool) {
    for _ in 0..40 {
        pass_until(e, |e| {
            pred(e) || matches!(e.pending(), Pending::ChooseCards { .. })
        });
        if pred(e) {
            return;
        }
        let Pending::ChooseCards {
            player,
            ref options,
            min,
            ..
        } = *e.pending()
        else {
            unreachable!()
        };
        let objects = options.iter().copied().take(usize::from(min)).collect();
        e.apply(player, PlayerAction::ChooseObjects { objects })
            .unwrap();
    }
    panic!("still asking: {:?}", e.pending());
}

/// P0 holds priority in this step of its own turn.
fn mine(e: &Engine<RegistryLookup>, step: Step) -> bool {
    e.state().turn.active == P0
        && e.state().turn.step == step
        && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
}

/// "Fading 4 … At the beginning of your upkeep, remove a fade counter from it.
/// If you can't, sacrifice it."
#[test]
fn it_fades_over_its_controllers_upkeeps_and_is_then_sacrificed() {
    let fade = baylee_cards_dsl::counters::FADE;
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 3)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    walk(&mut e, stack_is_empty);
    let wire = kit::obj(&e, P0, card());
    for left in (1..=4).rev() {
        walk(&mut e, |e| mine(e, Step::Upkeep));
        assert_eq!(counters_on(&e, wire, fade), left);
        walk(&mut e, |e| mine(e, Step::Draw));
        assert_eq!(counters_on(&e, wire, fade), left - 1);
        assert!(on_battlefield(&e, P0, card()).is_some());
    }
    walk(&mut e, |e| mine(e, Step::Upkeep));
    assert_eq!(counters_on(&e, wire, fade), 0);
    walk(&mut e, |e| mine(e, Step::Draw));
    assert!(on_battlefield(&e, P0, card()).is_none(), "sacrificed");
}
