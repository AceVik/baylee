//! "Put it into your hand or graveyard" (Dark Tutor), as the house answers it.

use super::*;
use baylee_view::{RulesFace, StackItem};

const ME: PlayerId = PlayerId::new(0);
const FOUND: u32 = 90;

/// Whether `profile` takes `found` into the hand off its Dark Tutor, with
/// `lands` Swamps in play and `hand` in hand.
fn takes(profile: AIProfile, lands: u32, hand: &[&str], found: &str) -> bool {
    let swamp = |slot| carded(permanent(obj(slot), ME, 0), "Swamp", TypeSet::LAND);
    let mut view = view(0, &[20, 20], (1..=lands).map(swamp).collect());
    let hand = (40..).zip(hand).map(|(slot, name)| hand_card(slot, name));
    view.hand = hand.collect();
    let card = hand_card(FOUND, found);
    let mut shown = carded(permanent(obj(FOUND), ME, 0), found, card.types);
    shown.mana_value = card.mana_value;
    view.looking_at = vec![shown];
    let hela = "Hela, Mistress of Darkness";
    let mut tutor = carded(permanent(obj(91), ME, 0), hela, TypeSet::SORCERY);
    let mut identity = tutor.card.expect("a pool card");
    identity.face = 1;
    tutor.card = Some(identity);
    tutor.rules = Some(RulesFace {
        card: identity.index,
        face: 1,
    });
    tutor.stack_item = Some(StackItem::Spell);
    view.stack = vec![tutor];
    let pending = Pending::ChooseCards {
        player: ME,
        options: vec![obj(FOUND)],
        min: 0,
        max: 1,
        prompt: ChoicePrompt::PutIntoHand,
        total: None,
    };
    match HeuristicAgent::new(profile).act(&view, &pending) {
        PlayerAction::ChooseObjects { objects } if objects.is_empty() => false,
        PlayerAction::ChooseObjects { objects } if objects == [obj(FOUND)] => true,
        other => panic!("cards were asked for: {other:?}"),
    }
}

/// A creature far out of reach goes where the spell in hand gets it from.
#[test]
fn a_creature_out_of_reach_is_buried_for_the_spell_that_returns_it() {
    for spell in ["Zombify", "Reanimate"] {
        assert!(!takes(AIProfile::EXPERT, 3, &[spell], "Griselbrand"));
    }
}

/// And every other card goes to the hand: with nothing to return it, one the
/// lands can cast, one the spell can not return, for a spell that is out of
/// reach itself, and for a profile that weighs no cards.
#[test]
fn without_a_reason_the_card_goes_to_the_hand() {
    let zombify = &["Zombify"];
    for (profile, lands, hand, found) in [
        (AIProfile::EXPERT, 3, &[][..], "Griselbrand"),
        (AIProfile::EXPERT, 7, zombify, "Griselbrand"),
        (AIProfile::EXPERT, 3, zombify, "Grizzly Bears"),
        (AIProfile::EXPERT, 3, zombify, "Swamp"),
        (AIProfile::EXPERT, 3, &["Unearth"], "Griselbrand"),
        (AIProfile::EXPERT, 2, zombify, "Griselbrand"),
        (AIProfile::NOVICE, 3, zombify, "Griselbrand"),
    ] {
        assert!(
            takes(profile, lands, hand, found),
            "{lands} {hand:?} {found}"
        );
    }
}
