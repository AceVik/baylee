//! `crates/cards/sets/2006/src/dis/trygon_predator.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn trygon_predator() -> CardIndex {
    card_index("c744b5f4-fbcf-48b8-9d60-5e9c6ac297e0")
}

/// Trygon Predator ({1}{G}{U} 2/3 Beast):
/// "Flying."
/// "Whenever this creature deals combat damage to a player, you may destroy
/// target artifact or enchantment that player controls."
#[test]
fn trygon_predator_flies_and_may_destroy_damaged_players_artifact() {
    for accept in [true, false] {
        let mut e = lk::game(
            SEED + u64::from(accept),
            &[trygon_predator(), sol_ring()],
            &[sol_ring(), index::GRIZZLY_BEARS],
            &[],
            &[],
        );
        let predator = lk::obj(&e, lk::P0, trygon_predator());
        let my_ring = lk::obj(&e, lk::P0, sol_ring());
        let their_ring = lk::obj(&e, lk::P1, sol_ring());
        let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

        let offer = lk::attack(&mut e, &[predator]);
        assert!(!lk::may_block(&offer, bears, predator));
        lk::block(&mut e, &[]);

        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
            unreachable!()
        };
        assert_eq!(
            options,
            vec![their_ring],
            "only artifact/enchantment controlled by the damaged player"
        );
        assert!(!options.contains(&my_ring));
        lk::aim(&mut e, &[their_ring], &[]);

        pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
        lk::yes_no(&mut e, accept);
        lk::through_combat(&mut e);

        assert_eq!(lk::life(&e, lk::P1), 18);
        assert_eq!(
            lk::zone_of(&e, their_ring),
            if accept {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}
