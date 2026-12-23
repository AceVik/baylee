//! Wrexial, the Risen Deep: an instant or sorcery of the damaged player's
//! graveyard is cast for nothing and then exiled.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("fd36cc16-d3d9-4c9d-9d28-bbe7e5459d75")
}

/// Player 0 attacks player 1 with exactly these; nothing has blocked yet.
#[track_caller]
fn swing(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = kit::attackers_offered(e);
    assert!(
        attackers.iter().all(|a| able.contains(a)),
        "they may attack"
    );
    let at = |a: &ObjectId| (*a, Defender::Player(P1));
    let attackers = attackers.iter().map(at).collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}

/// "Whenever Wrexial deals combat damage to a player, you may cast target
/// instant or sorcery card from that player's graveyard without paying its
/// mana cost. If that spell would be put into a graveyard, exile it instead."
#[test]
fn it_casts_a_card_of_the_damaged_players_graveyard() {
    let (bolt, bears) = (index::LIGHTNING_BOLT, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt], &[bolt, bears]);
    let wrexial = kit::obj(&e, P0, card());
    kit::into_graveyard(&mut e, P0, bolt);
    kit::into_graveyard(&mut e, P1, bears);
    let theirs = kit::into_graveyard(&mut e, P1, bolt);
    swing(&mut e, &[wrexial]);
    assert_eq!(pass_until_targets(&mut e, P0), [theirs]);
    kit::aim(&mut e, &[theirs], &[]);
    assert_eq!(kit::card_choice(&mut e), (P0, vec![theirs]));
    kit::choose(&mut e, &[theirs]);
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 20 - 5 - 3);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Exile);
}

/// "Islandwalk, swampwalk"
#[test]
fn a_swamp_or_an_island_of_the_defender_makes_it_unblockable() {
    for (land, blockable) in [
        (index::SWAMP, false),
        (index::ISLAND, false),
        (index::FOREST, true),
    ] {
        let mut e = kit::game_now(SEED, &[card()], &[land, index::HILL_GIANT], &[], &[]);
        let wrexial = kit::obj(&e, P0, card());
        let giant = kit::obj(&e, P1, index::HILL_GIANT);
        swing(&mut e, &[wrexial]);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseBlockers { .. })
                || e.state().turn.phase == Phase::SecondMain
        });
        let may = match e.pending() {
            Pending::ChooseBlockers { blockers, .. } => kit::may_block(blockers, giant, wrexial),
            _ => false,
        };
        assert_eq!(may, blockable, "{land:?}");
    }
}
