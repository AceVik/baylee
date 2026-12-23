//! Teferi's Reproach: the opponent is out of reach, and their board is gone,
//! until their own next turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const REPROACH: CardIndex = index::TEFERI_S_REPROACH;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
const MERCY: CardIndex = index::ANGEL_S_MERCY;
const BOLT: CardIndex = index::LIGHTNING_BOLT;

fn phased_out(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    let object = e.state().object(id).expect("object exists");
    object.status.contains(Status::PHASED_OUT)
}

/// `seat` gains 7 life, if their life total lets them.
fn mercy(e: &mut Engine<RegistryLookup>, seat: PlayerId) {
    pass_until(
        e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == seat),
    );
    kit::float(e, seat, &[(ManaColor::White, 4)]);
    cast_with_floating(e, seat, MERCY);
    kit::settle(e);
}

/// "Until that player's next turn, they gain protection from everything and
/// their life total can't change. All nonland permanents they control phase
/// out." All of it is about the opponent and ends as their turn begins.
#[test]
fn the_opponent_is_out_of_reach_until_their_turn() {
    let forest = forest();
    let hand = [REPROACH, BOLT, MERCY];
    let mut e = kit::game_now(SEED, &[BEARS], &[BEARS, forest], &hand, &[MERCY, MERCY]);
    let [mine, theirs] = [P0, P1].map(|seat| kit::obj(&e, seat, BEARS));
    let land = kit::obj(&e, P1, forest);
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    let reproach = in_hand(&e, P0, REPROACH).unwrap();
    cast_with_floating(&mut e, P0, REPROACH);
    e.apply(P0, PlayerAction::ChoosePlayer(P1)).expect("P1");
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, reproach), Zone::Exile);
    assert!(phased_out(&e, theirs));
    assert!(!phased_out(&e, land) && !phased_out(&e, mine));

    mercy(&mut e, P0);
    assert_eq!(kit::life(&e, P0), 27, "my own life total still changes");
    mercy(&mut e, P1);
    assert_eq!(kit::life(&e, P1), 20, "theirs does not");
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
    );
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, BOLT);
    let Pending::ChooseTargets { player_options, .. } = e.pending().clone() else {
        panic!("a target for the Bolt, got {:?}", e.pending());
    };
    assert!(player_options.contains(&P0) && !player_options.contains(&P1));
    kit::aim(&mut e, &[], &[P0]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P0), 24);
    kit::attack(&mut e, &[mine]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 20, "the damage is prevented");

    kit::next_main(&mut e, P1);
    assert!(
        !phased_out(&e, theirs),
        "it phased in with their untap step"
    );
    mercy(&mut e, P1);
    assert_eq!(kit::life(&e, P1), 27, "their turn has begun");
}
