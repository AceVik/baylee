//! Essence Symbiote, played: a creature that mutates is bigger for it, whether the new part is over or under.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("9875cb1b-d67e-4ac4-8c16-164f28d4e4d4")
}

#[test]
fn the_merged_creature_grows_and_you_gain_two() {
    for under in [0_usize, 1] {
        let mut e = kit::game_now(
            SEED,
            &[card(), gray_ogre()],
            &[],
            &[index::DREAMTAIL_HERON],
            &[],
        );
        let [symbiote, ogre] = [card(), gray_ogre()].map(|c| kit::obj(&e, P0, c));
        let heron = in_hand(&e, P0, index::DREAMTAIL_HERON).unwrap();
        kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
        e.apply(P0, PlayerAction::CastSpell { card: heron })
            .expect("the mutate cost is all there is");
        kit::aim(&mut e, &[ogre], &[]);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCastMode { .. })
        });
        e.apply(P0, PlayerAction::ChooseMode(under)).unwrap();
        kit::settle(&mut e);
        let p1p1 = baylee_cards_dsl::CounterKind::P1P1;
        assert_eq!(counters_on(&e, ogre, p1p1), 1, "that creature");
        assert_eq!(counters_on(&e, symbiote, p1p1), 0);
        assert_eq!(kit::life(&e, P0), 22);
        let expected = if under == 0 { (4, 5) } else { (3, 3) };
        assert_eq!(pt(&e, ogre), expected);
    }
}
