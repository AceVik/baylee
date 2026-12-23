//! Ayesha Tanaka, Armorer — {3}{W}{U} — Legendary Creature — Human Artificer (2/4)
//! Cheap artifacts come along, and theirs open the way.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("59fcd09c-4633-457e-b36a-488e94c1c941")
}

/// "Whenever Ayesha Tanaka attacks, look at the top four cards of your library.
/// You may put any number of artifact cards with mana value less than or equal
/// to Ayesha Tanaka's power from among them onto the battlefield tapped. Put the
/// rest on the bottom of your library in a random order."
#[test]
fn artifacts_no_dearer_than_her_power_enter_tapped() {
    let (ring, sable, golem, bears) = (
        index::SOL_RING,
        index::BRONZE_SABLE,
        index::STONE_GOLEM,
        index::GRIZZLY_BEARS,
    );
    let hand = [ring, sable, golem, bears];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
    let [one, two, five, creature] = hand.map(|c| kit::put_on_top(&mut e, P0, c));
    let ayesha = kit::obj(&e, P0, card());
    kit::attackers_offered(&mut e);
    let attackers = vec![(ayesha, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    let (player, offer) = kit::card_choice(&mut e);
    assert_eq!(player, P0);
    assert_eq!(offer.len(), 2, "the Golem costs five, the Bears are none");
    assert!(offer.contains(&one) && offer.contains(&two));
    kit::choose(&mut e, &[one, two]);
    kit::settle(&mut e);
    for id in [one, two] {
        assert_eq!(kit::zone_of(&e, id), Zone::Battlefield);
        assert!(kit::tapped(&e, id));
    }
    let library = e.state().zones.list(ZoneLocation::Library(P0));
    assert!(library[..2].contains(&five) && library[..2].contains(&creature));
}

/// "Ayesha Tanaka can't be blocked as long as defending player controls three
/// or more artifacts."
#[test]
fn three_artifacts_of_theirs_let_her_through() {
    let (bears, ring) = (index::GRIZZLY_BEARS, index::SOL_RING);
    for artifacts in [2, 3] {
        let mut theirs = vec![bears];
        theirs.resize(1 + artifacts, ring);
        let mut e = kit::game_now(SEED, &[card()], &theirs, &[], &[]);
        let (ayesha, blocker) = (kit::obj(&e, P0, card()), kit::obj(&e, P1, bears));
        kit::attackers_offered(&mut e);
        let attackers = vec![(ayesha, Defender::Player(P1))];
        e.apply(P0, PlayerAction::DeclareAttackers { attackers })
            .unwrap();
        kit::resolve_with(&mut e, &[]);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseBlockers { .. })
        });
        let Pending::ChooseBlockers { blockers, .. } = e.pending().clone() else {
            unreachable!()
        };
        assert_eq!(kit::may_block(&blockers, blocker, ayesha), artifacts < 3);
    }
}

/// Until rules revision 5 the card was a stub: in a game below 6 she attacks
/// and nothing happens (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_looks_at_nothing() {
    let mut e = kit::game_at(5, SEED, &[card()], &[], &[index::SOL_RING], &[]);
    let ring = kit::put_on_top(&mut e, P0, index::SOL_RING);
    let ayesha = kit::obj(&e, P0, card());
    kit::attack(&mut e, &[ayesha]);
    assert_eq!(kit::top_of(&e, P0, 1), [ring]);
}
