//! Esix, Fractal Bloom (C21), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn esix() -> CardIndex {
    card_index("9d22960b-babc-4cf3-b228-d32e13bc6014")
}

fn alarm(e: &mut Engine<RegistryLookup>) {
    lk::float(e, lk::P0, &[(ManaColor::White, 2)]);
    lk::cast_until_asked(e, lk::P0, index::RAISE_THE_ALARM);
}

fn originals(e: &Engine<RegistryLookup>) -> Vec<ObjectId> {
    let Pending::ChooseTargets {
        player,
        options,
        min,
        max,
        ..
    } = e.pending()
    else {
        panic!("a creature was to be chosen, got {:?}", e.pending());
    };
    assert_eq!((*player, *min, *max), (lk::P0, 0, 1));
    options.clone()
}

/// "The first time you would create one or more tokens during each of your
/// turns, you may instead choose a creature other than Esix and create that
/// many tokens that are copies of that creature."
#[test]
fn esix_makes_the_first_tokens_of_your_turn_copies_of_any_other_creature() {
    let mut e = lk::game_now(
        SEED,
        &[esix()],
        &[index::GRIZZLY_BEARS],
        &[index::RAISE_THE_ALARM; 4],
        &[],
    );
    let esix_id = lk::obj(&e, lk::P0, esix());
    let chars = e.state().object(esix_id).unwrap().characteristics();
    assert!(chars.keywords.contains(KeywordSet::FLYING));
    let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    alarm(&mut e);
    assert_eq!(originals(&e), [bears], "anyone's creature, and not Esix");
    lk::aim(&mut e, &[bears], &[]);
    lk::go_on(&mut e);
    assert_eq!(lk::token_names(&e, lk::P0), ["Grizzly Bears"; 2]);

    alarm(&mut e);
    assert!(stack_is_empty(&e), "the second time asks nothing");
    assert_eq!(lk::token_names(&e, lk::P0)[2..], ["Soldier", "Soldier"]);

    // "During each of your turns": not an opponent's.
    lk::to_step(&mut e, lk::P1, baylee_engine::turn::Step::Upkeep);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    assert_eq!(e.state().turn.active, lk::P1);
    alarm(&mut e);
    assert!(stack_is_empty(&e), "nothing is asked in their turn");

    // The next of your turns is a first time again, and "may" is a choice.
    lk::to_step(&mut e, lk::P0, baylee_engine::turn::Step::Upkeep);
    assert_eq!(e.state().turn.active, lk::P0);
    alarm(&mut e);
    let options = originals(&e);
    assert_eq!(
        options.len(),
        1 + 6,
        "the Bears and six tokens: {options:?}"
    );
    lk::aim(&mut e, &[], &[]);
    lk::go_on(&mut e);
    assert_eq!(lk::token_names(&e, lk::P0)[6..], ["Soldier", "Soldier"]);
}

/// With no other creature there is nothing to choose, and nothing is asked.
#[test]
fn esix_alone_creates_what_was_to_be_created() {
    let mut e = lk::game_now(SEED, &[esix()], &[], &[index::RAISE_THE_ALARM], &[]);
    alarm(&mut e);
    assert!(stack_is_empty(&e));
    assert_eq!(lk::token_names(&e, lk::P0), ["Soldier"; 2]);
}
