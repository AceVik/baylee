//! Serum-Core Chimera — {2}{U}{R} — Creature — Phyrexian Chimera (2/4)
//! Oil from spells, a card for the oil, and a burn for the card.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ed54a59b-b24c-4681-b862-fa634fe759fd")
}

const OIL: CounterKind = baylee_cards_dsl::counters::OIL;

/// "Whenever you cast a noncreature spell, put an oil counter on this
/// creature."
#[test]
fn a_noncreature_spell_is_an_oil_counter() {
    let (memnite, petal) = (index::MEMNITE, index::LOTUS_PETAL);
    let mut e = kit::game_now(SEED, &[card()], &[], &[memnite, petal], &[]);
    let chimera = kit::obj(&e, P0, card());
    kit::cast_at(&mut e, P0, memnite, &[], &[]);
    assert_eq!(counters_on(&e, chimera, OIL), 0);
    kit::cast_at(&mut e, P0, petal, &[], &[]);
    assert_eq!(counters_on(&e, chimera, OIL), 1);
}

/// "Remove three oil counters from this creature: Draw a card. Then you may
/// discard a nonland card. When you discard a card this way, this creature
/// deals 3 damage to target creature or planeswalker."
#[test]
fn a_discarded_nonland_card_burns_a_creature() {
    let (giant, bears, forest) = (index::HILL_GIANT, index::GRIZZLY_BEARS, index::FOREST);
    for discard in [true, false] {
        let hand = [bears, forest];
        let mut e = kit::game_now(SEED, &[card()], &[giant], &hand, &[]);
        let (chimera, theirs) = (kit::obj(&e, P0, card()), kit::obj(&e, P1, giant));
        let [spell, land] = hand.map(|c| in_hand(&e, P0, c).unwrap());
        kit::set_counters(&mut e, chimera, OIL, 3);
        activate(&mut e, P0, card(), 1);
        assert_eq!(counters_on(&e, chimera, OIL), 0);
        let (player, offer) = kit::card_choice(&mut e);
        assert_eq!(player, P0);
        assert!(offer.contains(&spell) && !offer.contains(&land));
        assert_eq!(kit::cards_in_hand(&e, P0), 3, "the card came first");
        kit::choose(&mut e, if discard { &offer } else { &[] });
        if discard {
            pass_until(&mut e, |e| {
                matches!(e.pending(), Pending::ChooseTargets { .. })
            });
            kit::aim(&mut e, &[theirs], &[]);
        }
        kit::settle(&mut e);
        let giant_is = if discard {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        assert_eq!(kit::zone_of(&e, theirs), giant_is);
        let spell_is = if discard { Zone::Graveyard } else { Zone::Hand };
        assert_eq!(kit::zone_of(&e, spell), spell_is);
    }
}
