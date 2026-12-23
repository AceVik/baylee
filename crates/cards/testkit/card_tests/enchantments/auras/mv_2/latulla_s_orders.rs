//! Latulla's Orders, played: cast on an attacker nobody blocked, it breaks an artifact of the player hit.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("2f3c66db-efc1-4571-a4db-371a3d532615")
}

#[test]
fn the_enchanted_attacker_breaks_the_defenders_artifact() {
    let mut e = kit::game_now(
        SEED,
        &[gray_ogre(), sol_ring()],
        &[sol_ring()],
        &[card()],
        &[],
    );
    let ogre = kit::obj(&e, P0, gray_ogre());
    let [mine, theirs] = [P0, P1].map(|seat| kit::obj(&e, seat, sol_ring()));
    kit::attack(&mut e, &[ogre]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    kit::cast_at(&mut e, P0, card(), &[ogre], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(options.objects, vec![theirs], "that player's artifacts");
    assert!(!options.objects.contains(&mine));
    kit::aim(&mut e, &[theirs], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, mine), Zone::Battlefield);
}
