#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn prevention_leaves_a_trigger_for_the_damage_and_draw() {
    let card = index::NEW_WAY_FORWARD;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[], &[], &[card], &[index::LIGHTNING_BOLT]);
        let bolt = in_hand(&e, P1, index::LIGHTNING_BOLT).unwrap();
        lk::pass_once(&mut e);
        lk::float(&mut e, P1, &[(ManaColor::Red, 1)]);
        cast_with_floating(&mut e, P1, index::LIGHTNING_BOLT);
        lk::aim(&mut e, &[], &[P0]);
        lk::pass_once(&mut e);
        lk::float(
            &mut e,
            P0,
            &[
                (ManaColor::Red, 3),
                (ManaColor::White, 1),
                (ManaColor::Blue, 1),
            ],
        );
        cast_with_floating(&mut e, P0, card);
        lk::go_on(&mut e);
        let Pending::ChooseDamageSource {
            choice, options, ..
        } = e.pending().clone()
        else {
            panic!("expected a damage source, got {:?}", e.pending())
        };
        let source = options.into_iter().find(|s| s.object == bolt).unwrap();
        e.apply(P0, PlayerAction::ChooseDamageSource { choice, source })
            .unwrap();
        pass_until(&mut e, |e| {
            lk::zone_of(e, bolt) == Zone::Graveyard
                && matches!(e.pending(), Pending::Priority { .. })
        });
        assert_eq!(lk::life(&e, P0), 20);
        assert_eq!(lk::life(&e, P1), if revision >= 9 { 20 } else { 17 });
        assert_eq!(lk::cards_in_hand(&e, P0), if revision >= 9 { 0 } else { 3 });
        lk::settle(&mut e);
        assert_eq!(lk::life(&e, P1), 17);
        assert_eq!(lk::cards_in_hand(&e, P0), 3);
    }
}
