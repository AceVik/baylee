//! Willie Lumpkin: a card for you, and one for them if they leave you alone.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const WILLIE: CardIndex = index::WILLIE_LUMPKIN_POSTMAN;
const BEARS: CardIndex = index::GRIZZLY_BEARS;

/// Whether the Bears of `P1` may attack in the coming turn of theirs.
fn they_may_attack(e: &mut Engine<RegistryLookup>) -> bool {
    kit::next_main(e, P1);
    let bears = kit::obj(e, P1, BEARS);
    pass_until(e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
            || e.state().turn.phase == Phase::SecondMain
    });
    let may = matches!(
        e.pending(),
        Pending::ChooseAttackers { attackers, .. } if attackers.contains(&bears)
    );
    if may {
        let attackers = vec![(bears, Defender::Player(P0))];
        let legal = e
            .apply(P1, PlayerAction::DeclareAttackers { attackers })
            .is_ok();
        assert!(legal, "offered, and refused");
    }
    may
}

/// "Willie Lumpkin can't be blocked."
#[test]
fn nobody_blocks_him() {
    let mut e = kit::game_now(SEED, &[WILLIE], &[BEARS], &[], &[]);
    let [willie, bears] = [(P0, WILLIE), (P1, BEARS)].map(|(seat, card)| kit::obj(&e, seat, card));
    kit::attackers_offered(&mut e);
    let attackers = vec![(willie, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseBlockers { .. } | Pending::YesNo { .. }
        )
    });
    if let Pending::ChooseBlockers { blockers, .. } = e.pending() {
        assert!(!kit::may_block(blockers, bears, willie));
    }
}

/// "You draw a card and that player may draw a card. If they do, that player
/// can't attack you or permanents you control during their next turn": that
/// turn and no other, and nothing of it for a no.
#[test]
fn a_card_for_a_quiet_turn() {
    for takes in [true, false] {
        let mut e = kit::game_now(SEED, &[WILLIE], &[BEARS], &[], &[]);
        let willie = kit::obj(&e, P0, WILLIE);
        kit::attackers_offered(&mut e);
        let attackers = vec![(willie, Defender::Player(P1))];
        e.apply(P0, PlayerAction::DeclareAttackers { attackers })
            .unwrap();
        assert_eq!(kit::until_asked(&mut e), P1, "they decide, not I");
        assert_eq!(kit::cards_in_hand(&e, P0), 1, "mine comes first");
        e.apply(P1, PlayerAction::YesNo(takes)).unwrap();
        kit::settle(&mut e);
        assert_eq!(kit::life(&e, P1), 19);
        assert_eq!(kit::cards_in_hand(&e, P1), usize::from(takes));
        assert_eq!(they_may_attack(&mut e), !takes, "in their next turn");
        assert!(they_may_attack(&mut e), "in the one after it");
    }
}

/// Nobody can choose to draw a card they may not draw (CR 121.3): they are
/// not asked, did not do it, and attack as they like. Their card before it is
/// the one Spirit of the Labyrinth lets them have this turn.
#[test]
fn who_may_not_draw_is_not_asked() {
    let board = [WILLIE, index::SPIRIT_OF_THE_LABYRINTH];
    let hand = [index::ANCESTRAL_RECALL];
    let mut e = kit::game_now(SEED, &board, &[BEARS], &hand, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, index::ANCESTRAL_RECALL);
    kit::aim_player(&mut e, P1);
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P1), 1, "one of the three");
    let willie = kit::obj(&e, P0, WILLIE);
    kit::attackers_offered(&mut e);
    let attackers = vec![(willie, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    pass_until(&mut e, |e| {
        assert!(!matches!(e.pending(), Pending::YesNo { .. }), "nobody asks");
        e.state().turn.phase == Phase::SecondMain
    });
    assert_eq!((kit::life(&e, P1), kit::cards_in_hand(&e, P1)), (19, 1));
    assert!(they_may_attack(&mut e));
}
