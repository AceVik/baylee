#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn both_targets_must_move_or_neither_does() {
    use baylee_cards_dsl::CounterKind;
    let card = index::GOBLIN_FLECTOMANCER;
    let p2 = PlayerId::new(2);
    for leave in [false, true] {
        let mut e = Duel::table(SEED, forest(), 3)
            .at_revision(RULES_REVISION)
            .battlefield(0, &[card, index::GRIZZLY_BEARS])
            .battlefield(2, &[index::HILL_GIANT])
            .hand(0, &[index::COMMON_BOND])
            .start();
        keep_mulligans(&mut e);
        reach_main_phase(&mut e, P0);
        let spell = in_hand(&e, P0, index::COMMON_BOND).unwrap();
        let bear = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let giant = lk::obj(&e, p2, index::HILL_GIANT);
        lk::float(&mut e, P0, &[(ManaColor::Green, 2), (ManaColor::White, 1)]);
        cast_with_floating(&mut e, P0, index::COMMON_BOND);
        for _ in 0..2 {
            lk::aim(&mut e, &[bear], &[]);
        }
        activate(&mut e, P0, card, 0);
        lk::aim(&mut e, &[spell], &[]);
        lk::go_on(&mut e);
        lk::may(&mut e, P0, true);
        lk::aim(&mut e, &[giant], &[]);
        assert!(matches!(e.pending(), Pending::ChooseTargets { min: 1, .. }));
        if leave {
            e.apply(p2, PlayerAction::Concede).unwrap();
        } else {
            lk::aim(&mut e, &[giant], &[]);
        }
        lk::settle(&mut e);
        assert_eq!(
            counters_on(&e, if leave { bear } else { giant }, CounterKind::P1P1),
            2
        );
    }
}

#[test]
fn accepting_the_change_requires_another_target() {
    for revision in [8, RULES_REVISION] {
        let card = index::GOBLIN_FLECTOMANCER;
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::GRIZZLY_BEARS],
            &[index::HILL_GIANT],
            &[index::DOOM_BLADE],
            &[],
        );
        let spell = in_hand(&e, P0, index::DOOM_BLADE).unwrap();
        let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let giant = lk::obj(&e, P1, index::HILL_GIANT);
        lk::float(&mut e, P0, &[(ManaColor::Black, 2)]);
        cast_with_floating(&mut e, P0, index::DOOM_BLADE);
        lk::aim(&mut e, &[bears], &[]);
        activate(&mut e, P0, card, 0);
        lk::aim(&mut e, &[spell], &[]);
        lk::go_on(&mut e);
        lk::may(&mut e, P0, true);
        let Pending::ChooseTargets { min, options, .. } = e.pending() else {
            panic!("expected another target, got {:?}", e.pending())
        };
        assert_eq!(*min, u32::from(revision >= 9));
        assert_eq!(options.as_slice(), &[giant]);
        lk::aim(&mut e, &[giant], &[]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, giant), Zone::Graveyard);
        assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield);
    }
}
