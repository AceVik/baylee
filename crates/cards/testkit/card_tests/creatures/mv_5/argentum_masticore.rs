//! Argentum Masticore — {5} — Artifact Creature — Phyrexian Masticore (5/5)
//! It lives on cards, and each one can bring something down.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3ceee5c2-321c-49ec-ba49-1fac7f6ee2cc")
}

/// It is cast rather than dealt: on the battlefield from the start it would ask
/// for a card in the very first upkeep.
#[track_caller]
fn arrived(
    theirs: &[CardIndex],
    hand: &[CardIndex],
    their_hand: &[CardIndex],
) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(SEED, &[], theirs, hand, their_hand);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 5)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let masticore = kit::obj(&e, P0, card());
    (e, masticore)
}

/// "At the beginning of your upkeep, sacrifice this creature unless you discard
/// a card. When you discard a card this way, destroy target nonland permanent
/// an opponent controls with mana value less than or equal to the mana value of
/// the discarded card."
#[test]
fn the_discarded_cards_mana_value_is_the_limit() {
    let (giant, golem, bears) = (index::HILL_GIANT, index::STONE_GOLEM, index::GRIZZLY_BEARS);
    let theirs = [golem, giant, bears, index::FOREST];
    let (mut e, masticore) = arrived(&theirs, &[card(), giant], &[]);
    let spent = in_hand(&e, P0, giant).unwrap();
    let [five, four, two, land] = theirs.map(|c| kit::obj(&e, P1, c));
    kit::to_step(&mut e, P1, Step::Draw);
    let (player, offer) = kit::card_choice(&mut e);
    assert_eq!(player, P0);
    assert_eq!(e.state().turn.step, Step::Upkeep);
    assert!(offer.contains(&spent));
    kit::choose(&mut e, &[spent]);
    let options = pass_until_targets(&mut e, P0);
    assert_eq!(options.len(), 2);
    assert!(options.contains(&four) && options.contains(&two));
    assert!(!options.contains(&five) && !options.contains(&land));
    kit::aim(&mut e, &[four], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, four), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, masticore), Zone::Battlefield);
}

/// Without the discard it is sacrificed, and nothing else happens.
#[test]
fn it_dies_when_nothing_is_discarded() {
    let (giant, bears) = (index::HILL_GIANT, index::GRIZZLY_BEARS);
    let (mut e, masticore) = arrived(&[bears], &[card(), giant], &[]);
    let theirs = kit::obj(&e, P1, bears);
    kit::card_choice(&mut e);
    kit::choose(&mut e, &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, masticore), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Battlefield);
}

/// "First strike, protection from multicolored": the red and white Helix can't
/// aim at it, the red Bolt can.
#[test]
fn a_multicolored_spell_cannot_target_it() {
    for (spell, reaches) in [
        (index::LIGHTNING_HELIX, false),
        (index::LIGHTNING_BOLT, true),
    ] {
        let (mut e, masticore) = arrived(&[], &[card()], &[spell]);
        assert!(keywords(&e, masticore).contains(KeywordSet::FIRST_STRIKE));
        kit::pass_once(&mut e);
        let mana = [(ManaColor::Red, 1), (ManaColor::White, 1)];
        kit::float(&mut e, P1, &mana);
        cast_with_floating(&mut e, P1, spell);
        let Pending::ChooseTargets { options, .. } = e.pending() else {
            panic!("a target was expected, got {:?}", e.pending())
        };
        assert_eq!(options.contains(&masticore), reaches);
    }
}
