//! Stonebinder's Familiar, played: the first cards exiled in your turn count, and no others.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("87266dec-ac03-4f21-b235-67c14c3024db")
}

#[test]
fn only_the_first_exile_of_your_own_turn_counts() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[gray_ogre(), grizzly_bears(), index::CENTAUR_COURSER],
        &[
            swords_to_plowshares(),
            path_to_exile(),
            swords_to_plowshares(),
        ],
        &[],
    );
    let dog = kit::obj(&e, P0, card());
    let foes: Vec<_> = [gray_ogre(), grizzly_bears(), index::CENTAUR_COURSER]
        .map(|c| kit::obj(&e, P1, c))
        .to_vec();
    let p1p1 = baylee_cards_dsl::CounterKind::P1P1;
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    kit::cast_at(&mut e, P0, swords_to_plowshares(), &[foes[0]], &[]);
    assert_eq!(counters_on(&e, dog, p1p1), 1);
    kit::cast_at(&mut e, P0, swords_to_plowshares(), &[foes[1]], &[]);
    assert_eq!(counters_on(&e, dog, p1p1), 1, "once each turn");
    pass_until(&mut e, |e| {
        e.state().turn.active == P1
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, path_to_exile(), &[foes[2]], &[]);
    assert_eq!(kit::zone_of(&e, foes[2]), Zone::Exile);
    assert_eq!(counters_on(&e, dog, p1p1), 1, "not during your turn");
}
