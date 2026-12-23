//! Shambling Swarm, played: three counters where you like, and as many taken off again in the evening.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7807122e-917f-4a79-876e-d1c10f7a38ed")
}

#[test]
fn as_many_counters_go_as_came_and_a_dead_creature_stays_dead() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[craw_wurm(), llanowar_elves()],
        &[index::MURDER],
        &[],
    );
    let swarm = kit::obj(&e, P0, card());
    let [wurm, elves] = [craw_wurm(), llanowar_elves()].map(|c| kit::obj(&e, P1, c));
    let m1m1 = baylee_cards_dsl::CounterKind::M1M1;
    kit::set_counters(&mut e, wurm, m1m1, 1);
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, P0, index::MURDER);
    kit::aim(&mut e, &[swarm], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[wurm, elves], &[]);
    let Pending::ChooseNumber { player, .. } = e.pending().clone() else {
        panic!("the counters are divided, got {:?}", e.pending())
    };
    e.apply(player, PlayerAction::ChooseNumber(2)).unwrap();
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, wurm, m1m1), 3);
    assert_eq!(kit::zone_of(&e, elves), Zone::Graveyard);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(counters_on(&e, wurm, m1m1), 1, "two came this way, two go");
    assert_eq!(kit::zone_of(&e, elves), Zone::Graveyard);
}
