//! Narset Transcendent, one test for each of her loyalty abilities.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("e1de0c94-0ecc-425a-9b92-27c2745d07e7")
}

/// P0 with Narset on the battlefield at `loyalty`, and `hand` besides.
fn narset(loyalty: u16, hand: &[CardIndex], theirs: &[CardIndex]) -> Engine<RegistryLookup> {
    let hand = [&[card()], hand].concat();
    let mut e = kit::game_now(SEED, &[], &[], &hand, theirs);
    kit::float(&mut e, P0, &[(ManaColor::White, 2), (ManaColor::Blue, 2)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let id = kit::obj(&e, P0, card());
    kit::set_counters(&mut e, id, CounterKind::Loyalty, loyalty);
    e
}

#[test]
fn only_a_noncreature_nonland_card_comes_to_the_hand() {
    for (top, comes) in [(index::DIVINATION, true), (index::HILL_GIANT, false)] {
        let mut e = narset(6, &[top], &[]);
        let id = kit::put_on_top(&mut e, P0, top);
        activate(&mut e, P0, card(), 0);
        let (player, offer) = kit::card_choice(&mut e);
        assert_eq!(player, P0);
        assert_eq!(offer.contains(&id) && offer.len() == 1, comes);
        kit::choose(
            &mut e,
            if comes {
                std::slice::from_ref(&id)
            } else {
                &[]
            },
        );
        kit::settle(&mut e);
        let there = if comes { Zone::Hand } else { Zone::Library };
        assert_eq!(kit::zone_of(&e, id), there);
    }
}

/// The next instant or sorcery rebounds: exiled as it resolves, cast again
/// for nothing at the next upkeep. The one after it does not.
#[test]
fn the_next_spell_rebounds_and_no_other() {
    let shocks = [index::SHOCK, index::LIGHTNING_STRIKE];
    let mut e = narset(6, &shocks, &[]);
    let [shock, strike] = shocks.map(|c| in_hand(&e, P0, c).unwrap());
    activate(&mut e, P0, card(), 1);
    kit::settle(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, index::SHOCK, &[], &[P1]);
    kit::cast_at(&mut e, P0, index::LIGHTNING_STRIKE, &[], &[P1]);
    assert_eq!(kit::life(&e, P1), 15);
    assert_eq!(kit::zone_of(&e, shock), Zone::Exile);
    assert_eq!(
        kit::zone_of(&e, strike),
        Zone::Graveyard,
        "the next one only"
    );

    assert_eq!(kit::until_asked(&mut e), P0);
    assert_eq!(e.state().turn.step, Step::Upkeep);
    kit::yes_no(&mut e, true);
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 13, "the Shock again");
    assert_eq!(kit::zone_of(&e, shock), Zone::Graveyard);
}

#[test]
fn her_emblem_leaves_opponents_creature_spells_only() {
    let mut e = narset(9, &[], &[index::SHOCK, index::GRIZZLY_BEARS]);
    activate(&mut e, P0, card(), 2);
    kit::settle(&mut e);
    assert!(on_battlefield(&e, P0, card()).is_none(), "nine of nine");
    reach_their_main_phase(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1), (ManaColor::Green, 2)]);
    assert!(!kit::castable(&e, P1, index::SHOCK));
    assert!(kit::castable(&e, P1, index::GRIZZLY_BEARS));
}
