//! Detritivore, played: a nonbasic land for every counter, and it is as big as the rubble.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ba5fa5ca-f72d-49dd-9f86-e6e1292f5bf0")
}

#[test]
fn it_eats_nonbasic_lands_and_grows_by_them() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[index::PAINTED_BLUFFS, scavenger_grounds(), forest()],
        &[card()],
        &[],
    );
    let beast = in_hand(&e, P0, card()).unwrap();
    let lands = [index::PAINTED_BLUFFS, scavenger_grounds()].map(|c| kit::obj(&e, P1, c));
    let woods = kit::obj(&e, P1, forest());
    kit::float(&mut e, P0, &[(ManaColor::Red, 6)]);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: beast,
            ability_index: 1,
        },
    )
    .unwrap();
    e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
    for land in lands {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
            unreachable!()
        };
        assert!(options.objects.contains(&land) && !options.objects.contains(&woods));
        kit::aim(&mut e, &[land], &[]);
        pass_until(&mut e, |e| kit::zone_of(e, land) == Zone::Graveyard);
    }
    pass_until(&mut e, |e| {
        kit::zone_of(e, beast) == Zone::Battlefield && stack_is_empty(e)
    });
    assert_eq!(pt(&e, beast), (2, 2));
}
