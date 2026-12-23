//! Innocuous Researcher: untapped lands, and no spells until your next turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ef764497-800e-4cbd-805e-7635919a983c")
}

/// "Each player reveals the top card of their library. For each nonland card
/// revealed this way, you investigate. Then each player draws a card."
#[test]
fn one_nonland_card_is_one_clue() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt], &[]);
    let researcher = kit::obj(&e, P0, card());
    let top = kit::put_on_top(&mut e, P0, bolt);
    strike(&mut e, &[researcher]);
    kit::settle(&mut e);
    assert_eq!(tokens_of(&e, P0).len(), 1, "a Bolt here, a Forest there");
    assert_eq!(kit::zone_of(&e, top), Zone::Hand);
    assert_eq!(kit::cards_in_hand(&e, P1), 1);
}

/// "At the beginning of your end step, you may untap all lands you control. If
/// you do, you can't cast spells until your next turn."
#[test]
fn rested_lands_cost_a_round_of_spells() {
    for rests in [true, false] {
        let (forest, bolt) = (index::FOREST, index::LIGHTNING_BOLT);
        let mut e = kit::game_now(SEED, &[card(), forest], &[], &[bolt], &[]);
        let land = kit::obj(&e, P0, forest);
        let state = e.dev_state_mut(P0).unwrap();
        state
            .object_mut(land)
            .unwrap()
            .status
            .insert(Status::TAPPED);
        e.refresh_offer();
        assert_eq!(kit::until_asked(&mut e), P0);
        kit::yes_no(&mut e, rests);
        kit::settle(&mut e);
        assert_eq!(kit::tapped(&e, land), !rests);

        pass_until(&mut e, |e| {
            e.state().turn.active == P1
                && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
        });
        kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
        assert_eq!(kit::castable(&e, P0, bolt), !rests);

        kit::next_main(&mut e, P0);
        kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
        assert!(kit::castable(&e, P0, bolt), "until your next turn");
    }
}

/// Attacks with these creatures. Nothing can block, so no block is asked for.
#[track_caller]
fn strike(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = kit::attackers_offered(e);
    assert!(attackers.iter().all(|a| able.contains(a)));
    let attackers = attackers
        .iter()
        .map(|a| (*a, Defender::Player(P1)))
        .collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}
