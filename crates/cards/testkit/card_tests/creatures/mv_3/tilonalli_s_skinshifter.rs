//! Tilonalli's Skinshifter: it attacks as what attacks beside it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const SHIFTER: CardIndex = index::TILONALLI_S_SKINSHIFTER;
const SERRA: CardIndex = index::SERRA_ANGEL;
const ISAMARU: CardIndex = index::ISAMARU_HOUND_OF_KONDA;

/// "Whenever this creature attacks, it becomes a copy of another target
/// nonlegendary attacking creature until end of turn."
#[test]
fn it_is_the_other_attacker_until_the_turn_ends() {
    let mut e = kit::game_now(SEED, &[SHIFTER, SERRA, ISAMARU], &[SERRA], &[], &[]);
    let [shifter, serra, dog] = [SHIFTER, SERRA, ISAMARU].map(|c| kit::obj(&e, P0, c));
    kit::attackers_offered(&mut e);
    let attackers = [shifter, serra, dog]
        .map(|a| (a, Defender::Player(P1)))
        .to_vec();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target was expected, got {:?}", e.pending());
    };
    assert_eq!(
        options,
        [serra],
        "neither the legend, itself nor one that stays home"
    );
    kit::aim(&mut e, &[serra], &[]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, shifter), (4, 4));
    assert!(keywords(&e, shifter).contains(baylee_cards_dsl::KeywordSet::FLYING));
    kit::next_main(&mut e, P1);
    assert_eq!(pt(&e, shifter), (0, 1));
}
