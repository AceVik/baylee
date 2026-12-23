//! Urza's Sylex, played: six lands for each player, everything else at once, and its own
//! exile found a planeswalker before that.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::seats_kit::answer;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("fb4d99c2-daec-430a-9ca2-5a178a96618b")
}

/// The Sylex is activated with six mana floating; its trigger asks for {2}.
fn activated() -> Engine<RegistryLookup> {
    let mut mine = vec![card(), gray_ogre()];
    mine.extend([forest(); 8]);
    let mut theirs = vec![serra_angel(), index::SOL_RING];
    theirs.extend([forest(); 4]);
    let mut e = kit::game_now(SEED, &mine, &theirs, &[index::JACE_BELEREN], &[]);
    kit::put_on_top(&mut e, P0, index::JACE_BELEREN);
    kit::float(&mut e, P0, &[(ManaColor::White, 6)]);
    activate(&mut e, P0, card(), 0);
    kit::until_asked(&mut e);
    e
}

fn lands(e: &Engine<RegistryLookup>, seat: PlayerId) -> usize {
    on_board(e, seat)
        .into_iter()
        .filter(|&id| {
            e.state()
                .object(id)
                .unwrap()
                .characteristics()
                .types
                .contains(TypeSet::LAND)
        })
        .count()
}

fn on_board(e: &Engine<RegistryLookup>, seat: PlayerId) -> Vec<ObjectId> {
    e.state()
        .battlefield_seen()
        .filter(|&id| e.state().object(id).is_some_and(|o| o.controller == seat))
        .collect()
}

#[test]
fn everyone_keeps_six_lands_and_nothing_else() {
    let mut e = activated();
    answer(&mut e, P0, false);
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!(player, P0);
    assert_eq!(options.len(), 8, "lands alone are offered");
    let kept = options[2..].to_vec();
    kit::choose(&mut e, &kept);
    // Player 1 has four lands: there is nothing to choose.
    kit::settle(&mut e);
    let mut mine = on_board(&e, P0);
    let mut chosen = kept;
    mine.sort_unstable();
    chosen.sort_unstable();
    assert_eq!(mine, chosen);
    assert_eq!(lands(&e, P1), 4);
    assert_eq!(on_board(&e, P1).len(), 4, "the angel and the ring are gone");
}

#[test]
fn its_own_exile_is_paid_for_before_any_land_is_chosen() {
    let mut e = activated();
    assert_eq!(kit::pool_total(&e, P0), 2);
    answer(&mut e, P0, true);
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!(player, P0);
    assert_eq!(options.len(), 1, "the planeswalker card: {options:?}");
    let jace = options[0];
    kit::choose(&mut e, &[jace]);
    assert_eq!(kit::pool_total(&e, P0), 0);
    let (_, lands) = kit::card_choice(&mut e);
    assert_eq!(lands.len(), 8, "and only then the lands");
    assert_eq!(kit::zone_of(&e, jace), Zone::Hand);
    assert_eq!(on_board(&e, P1).len(), 6, "nothing has been destroyed yet");
}

#[test]
fn it_is_a_sorcery_speed_ability() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::White, 4)]);
    assert!(kit::offered(&e, card(), P0, 0));
    pass_until(&mut e, |e| {
        e.state().turn.active == P1
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    kit::float(&mut e, P0, &[(ManaColor::White, 4)]);
    assert!(!kit::offered(&e, card(), P0, 0));
}
