//! Sorin, Lord of Innistrad: a Vampire, an emblem, and the dead on your side.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const SORIN: CardIndex = index::SORIN_LORD_OF_INNISTRAD;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const SERRA: CardIndex = index::SERRA_ANGEL;

fn with(board: &[CardIndex], theirs: &[CardIndex]) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(SEED, board, theirs, &[SORIN], &[]);
    kit::float(&mut e, P0, &[(ManaColor::White, 2), (ManaColor::Black, 2)]);
    kit::cast_at(&mut e, P0, SORIN, &[], &[]);
    let sorin = kit::obj(&e, P0, SORIN);
    kit::set_counters(&mut e, sorin, CounterKind::Loyalty, 7);
    (e, sorin)
}

/// "Create a 1/1 black Vampire creature token with lifelink."
#[test]
fn a_vampire_with_lifelink() {
    let (mut e, _) = with(&[], &[]);
    kit::use_ability(&mut e, P0, SORIN, 0, &[], &[]);
    let vampire = tokens_of(&e, P0)[0];
    assert_eq!(pt(&e, vampire), (1, 1));
    assert!(keywords(&e, vampire).contains(baylee_cards_dsl::KeywordSet::LIFELINK));
}

/// "You get an emblem with "Creatures you control get +1/+0.""
#[test]
fn the_emblem_strengthens_your_creatures() {
    let (mut e, _) = with(&[BEARS], &[BEARS]);
    kit::use_ability(&mut e, P0, SORIN, 1, &[], &[]);
    let bears = [kit::obj(&e, P0, BEARS), kit::obj(&e, P1, BEARS)];
    assert_eq!(bears.map(|b| pt(&e, b)), [(3, 2), (2, 2)]);
}

/// "Destroy up to three target creatures and/or other planeswalkers. Return
/// each card put into a graveyard this way to the battlefield under your
/// control": also a card of the other seat, and not what survives.
#[test]
fn the_dead_come_back_on_your_side() {
    let (mut e, sorin) = with(&[BEARS], &[SERRA, index::DARKSTEEL_COLOSSUS]);
    let bears = kit::obj(&e, P0, BEARS);
    let [serra, colossus] = [SERRA, index::DARKSTEEL_COLOSSUS].map(|c| kit::obj(&e, P1, c));
    activate(&mut e, P0, SORIN, 2);
    let Pending::ChooseTargets { options, max, .. } = e.pending().clone() else {
        panic!("targets were expected, got {:?}", e.pending());
    };
    assert!(
        max == 3 && !options.contains(&sorin),
        "another planeswalker, not himself"
    );
    kit::aim(&mut e, &[bears, serra, colossus], &[]);
    kit::settle(&mut e);
    let owners = [bears, serra, colossus]
        .map(|c| (kit::zone_of(&e, c), e.state().object(c).unwrap().controller));
    assert_eq!(
        owners,
        [
            (Zone::Battlefield, P0),
            (Zone::Battlefield, P0),
            (Zone::Battlefield, P1)
        ]
    );
}
