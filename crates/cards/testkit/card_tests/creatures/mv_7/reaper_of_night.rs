//! Reaper of Night: over an almost empty hand it flies; its Adventure empties
//! that hand.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d40e5a76-6c9a-47eb-b412-d3056cf36b3f")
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

/// Casts a half of the card in player 0's hand: 0 is the first.
#[track_caller]
fn cast_half(e: &mut Engine<RegistryLookup>, face: usize) {
    cast_with_floating(e, P0, card());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let half = choose_cast_kind(e, CastModeKind::Face(face));
        e.apply(P0, PlayerAction::ChooseMode(half)).unwrap();
    }
}

/// "Whenever this creature attacks, if defending player has two or fewer
/// cards in hand, it gains flying until end of turn."
#[test]
fn it_flies_over_two_cards_and_not_over_three() {
    let bears = index::GRIZZLY_BEARS;
    for (hand, flies) in [
        (&[bears, bears][..], true),
        (&[bears, bears, bears][..], false),
    ] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[], hand);
        let reaper = kit::obj(&e, P0, card());
        assert!(
            !keywords(&e, reaper).contains(KeywordSet::FLYING),
            "only by attacking"
        );
        swing(&mut e, &[reaper]);
        kit::settle(&mut e);
        assert_eq!(
            keywords(&e, reaper).contains(KeywordSet::FLYING),
            flies,
            "{}",
            hand.len()
        );
    }
}

/// "Target opponent discards two cards", and the card goes on an adventure.
#[test]
fn harvest_fear_discards_two_and_leaves_the_card_in_exile() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[bears, bears, bears]);
    let reaper = in_hand(&e, P0, card()).expect("in hand");
    cast_half(&mut e, 1);
    kit::aim_player(&mut e, P1);
    let (chooser, options) = kit::card_choice(&mut e);
    assert_eq!(
        (chooser, options.len()),
        (P1, 3),
        "whose hand it is chooses"
    );
    kit::choose(&mut e, &options[..2]);
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P1), 1);
    assert_eq!(kit::zone_of(&e, reaper), Zone::Exile);
}
