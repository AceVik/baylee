//! Golden Argosy: the crew sails away and is back, tapped, at the end step.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::turn::Step;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b636a16d-f5ca-443d-8e6f-a2c240700c36")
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

/// "Exile each creature that crewed it this turn. Return them to the
/// battlefield tapped under their owner's control at the beginning of the next
/// end step."
#[test]
fn the_crew_is_back_at_the_end_step() {
    let board = [
        card(),
        index::GRIZZLY_BEARS,
        index::LLANOWAR_ELVES,
        index::HILL_GIANT,
    ];
    let mut e = kit::game_now(SEED, &board, &[], &[], &[]);
    let [ship, bears, elves, giant] = board.map(|c| kit::obj(&e, P0, c));
    activate(&mut e, P0, card(), 0);
    kit::choose(&mut e, &[bears, elves]);
    kit::settle(&mut e);
    swing(&mut e, &[ship]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bears), Zone::Exile);
    assert_eq!(kit::zone_of(&e, elves), Zone::Exile);
    assert_eq!(kit::zone_of(&e, giant), Zone::Battlefield, "no sailor");
    kit::to_step(&mut e, P0, Step::End);
    kit::settle(&mut e);
    for sailor in [bears, elves] {
        assert_eq!(kit::zone_of(&e, sailor), Zone::Battlefield);
        assert!(kit::tapped(&e, sailor));
    }
}
