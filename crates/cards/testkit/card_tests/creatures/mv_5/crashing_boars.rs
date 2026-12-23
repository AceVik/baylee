//! Crashing Boars: the defender picks who has to stand in the way.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a4c59feb-e76a-4e08-b296-21c3e61cfc64")
}

/// "Whenever this creature attacks, defending player chooses an untapped creature they control. That
/// creature blocks this creature this turn if able."
#[test]
fn the_chosen_creature_has_to_block_the_boars() {
    let (bears, giant, ogre) = (index::GRIZZLY_BEARS, index::HILL_GIANT, gray_ogre());
    let mut e = kit::game_now(SEED, &[card()], &[bears, giant, ogre], &[], &[]);
    let boars = kit::obj(&e, P0, card());
    let [bears, giant, ogre] = [bears, giant, ogre].map(|c| kit::obj(&e, P1, c));
    e.dev_state_mut(P0).unwrap().set_tapped(ogre, true);

    kit::attackers_offered(&mut e);
    let attackers = vec![(boars, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    let (asked, mut options) = kit::card_choice(&mut e);
    options.sort();
    let mut untapped = vec![bears, giant];
    untapped.sort();
    assert_eq!((asked, options), (P1, untapped));
    kit::choose(&mut e, &[bears]);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    for refused in [vec![], vec![(giant, boars)]] {
        let blockers = PlayerAction::DeclareBlockers { blockers: refused };
        assert!(e.apply(P1, blockers).is_err(), "the bears must block");
    }
    kit::block(&mut e, &[(bears, boars)]);
    kit::through_combat(&mut e);
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(kit::life(&e, P1), 20);
}

/// Until rules revision 5 nobody had to block it (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_asks_for_no_blocker() {
    let mut e = kit::game_at(5, SEED, &[card()], &[gray_ogre()], &[], &[]);
    let boars = kit::obj(&e, P0, card());
    kit::attack(&mut e, &[boars]);
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 16);
}
