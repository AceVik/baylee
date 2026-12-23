//! Nashi, Moon's Legacy: exiles a legend from the graveyard and casts its copy.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ffa6c14e-3d8e-47a2-b102-d37538d60ef6")
}

/// "Whenever Nashi attacks, exile up to one target legendary or Rat card from
/// your graveyard and copy it. You may cast the copy." The copy is paid for,
/// arrives as a token, and the card stays exiled. The Bears are neither
/// legendary nor a Rat.
#[test]
fn it_casts_a_copy_of_a_legend_in_the_graveyard() {
    let (isamaru, rats, bears) = (
        index::ISAMARU_HOUND_OF_KONDA,
        index::MUCK_RATS,
        index::GRIZZLY_BEARS,
    );
    let hand = [isamaru, rats, bears];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
    let nashi = kit::obj(&e, P0, card());
    let [hound, rat, _] = hand.map(|c| kit::into_graveyard(&mut e, P0, c));
    kit::attackers_offered(&mut e);
    let attackers = vec![(nashi, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    let Pending::ChooseTargets { options, min, .. } = e.pending().clone() else {
        panic!("a target was expected, got {:?}", e.pending())
    };
    assert_eq!(min, 0, "up to one");
    assert_eq!(options.len(), 2);
    assert!(options.contains(&hound) && options.contains(&rat));
    kit::aim(&mut e, &[hound], &[]);
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    let (player, offer) = kit::card_choice(&mut e);
    assert_eq!((player, offer.len()), (P0, 1));
    assert_ne!(offer[0], hound, "the copy, not the card");
    kit::choose(&mut e, &offer);
    kit::settle(&mut e);
    assert_eq!(kit::pool_total(&e, P0), 0);
    assert_eq!(kit::zone_of(&e, hound), Zone::Exile);
    let tokens: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| e.state().object(*id).is_some_and(|o| !o.is_card()))
        .collect();
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&e, tokens[0]), (2, 2));
}
