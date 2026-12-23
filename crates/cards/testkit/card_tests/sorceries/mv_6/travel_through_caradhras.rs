//! Travel Through Caradhras: every vote for the pass finds a land, every vote for
//! the mines digs a card back up.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("2d47a98b-5700-4096-b080-32df4d79910c")
}

/// Casts it with a Bears and a Giant in the graveyard and lets both seats
/// vote: 0 for Redhorn Pass, 1 for the Mines of Moria.
#[track_caller]
fn council(mine: usize, theirs: usize) -> (Engine<RegistryLookup>, ObjectId, [ObjectId; 2]) {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), bears, giant], &[]);
    let dead = [bears, giant].map(|c| kit::into_graveyard(&mut e, P0, c));
    let spell = in_hand(&e, P0, card()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Green, 6)]);
    cast_with_floating(&mut e, P0, card());
    for voter in [P0, P1] {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCastMode { .. })
        });
        assert_eq!(e.pending().asked(), Some(voter), "starting with you");
        let ballot = if voter == P0 { mine } else { theirs };
        e.apply(voter, PlayerAction::ChooseMode(ballot)).unwrap();
    }
    (e, spell, dead)
}

/// "For each Redhorn Pass vote, search your library for a basic land card and
/// put it onto the battlefield tapped. … For each Mines of Moria vote, return
/// a card from your graveyard to your hand. Exile Travel Through Caradhras."
#[test]
fn a_split_vote_finds_a_land_and_returns_a_card() {
    let (mut e, spell, dead) = council(0, 1);
    let (_, lands) = kit::card_choice(&mut e);
    let land = lands[0];
    kit::resolve_with(&mut e, &[land, dead[0]]);
    assert_eq!(kit::zone_of(&e, land), Zone::Battlefield);
    assert!(kit::tapped(&e, land));
    assert_eq!(kit::zone_of(&e, dead[0]), Zone::Hand);
    assert_eq!(kit::zone_of(&e, dead[1]), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, spell), Zone::Exile);
}

/// Two votes for the mines return two cards, and nobody searches.
#[test]
fn both_votes_for_the_mines_return_both_cards() {
    let (mut e, _, dead) = council(1, 1);
    let library = library_size(&e, P0);
    kit::resolve_with(&mut e, &dead);
    assert_eq!(dead.map(|id| kit::zone_of(&e, id)), [Zone::Hand; 2]);
    assert_eq!(library_size(&e, P0), library);
}
