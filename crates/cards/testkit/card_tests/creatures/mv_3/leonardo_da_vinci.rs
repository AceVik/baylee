//! Leonardo da Vinci: a discarded artifact card comes back as a Thopter.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("92a287a0-b3cc-4040-a530-fb71510cfc67")
}

/// Uses the second ability and discards this card.
#[track_caller]
fn study(discard: CardIndex) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(SEED, &[card()], &[], &[discard], &[]);
    let gone = in_hand(&e, P0, discard).unwrap();
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 2)],
    );
    activate(&mut e, P0, card(), 1);
    kit::resolve_with(&mut e, &[gone]);
    assert_eq!(kit::cards_in_hand(&e, P0), 1);
    (e, gone)
}

/// "If the discarded card was an artifact card, exile it from your graveyard.
/// If you do, create a token that's a copy of it, except it's a 0/2 Thopter
/// artifact creature with flying in addition to its other types." and "Until
/// end of turn, Thopters you control have base power and toughness X/X".
#[test]
fn a_discarded_artifact_becomes_a_thopter() {
    let (mut e, gone) = study(index::BONESPLITTER);
    assert_eq!(kit::zone_of(&e, gone), Zone::Exile);
    let made = tokens_of(&e, P0);
    assert_eq!(made.len(), 1);
    assert_eq!(pt(&e, made[0]), (0, 2));
    let chars = e.state().object(made[0]).unwrap().characteristics();
    assert!(
        chars
            .types
            .contains(TypeSet::ARTIFACT.union(TypeSet::CREATURE))
    );
    assert!(chars.keywords.contains(KeywordSet::FLYING));

    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 3)],
    );
    kit::use_ability(&mut e, P0, card(), 0, &[], &[]);
    assert_eq!(pt(&e, made[0]), (1, 1), "one card in hand");
}

#[test]
fn any_other_card_stays_in_the_graveyard() {
    let (e, gone) = study(index::GRIZZLY_BEARS);
    assert_eq!(kit::zone_of(&e, gone), Zone::Graveyard);
    assert!(tokens_of(&e, P0).is_empty());
}
