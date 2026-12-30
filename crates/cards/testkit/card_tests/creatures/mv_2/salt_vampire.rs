//! Look privately at the whole hand before choosing from the nonlands.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::preset::RULES_REVISION;
use baylee_engine::event::GameEvent;

#[test]
fn salt_vampire_looks_at_the_whole_hand_privately() {
    let vampire = card_index("31c7453e-33b8-4eb6-abac-28cdb35fb993");
    for (revision, has_spell) in [(8, true), (RULES_REVISION, true), (RULES_REVISION, false)] {
        let mut hand = vec![forest()];
        if has_spell {
            hand.push(sol_ring());
        }
        let mut e = lk::game_at(revision, SEED, &[swamp(), swamp()], &[], &[vampire], &hand);
        let land = in_hand(&e, lk::P1, forest()).unwrap();
        let other = in_hand(&e, lk::P1, sol_ring());
        cast_from_hand(&mut e, lk::P0, vampire);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        lk::aim(&mut e, &[], &[lk::P1]);
        lk::go_on(&mut e);
        if revision >= 9 {
            let Pending::ChooseCards {
                player,
                options,
                prompt: ChoicePrompt::LookAtHand,
                min: 0,
                max: 0,
                ..
            } = e.pending()
            else {
                panic!("expected a private look, got {:?}", e.pending());
            };
            assert_eq!(*player, lk::P0);
            assert_eq!(options, e.state.zones.list(ZoneLocation::Hand(lk::P1)));
            lk::choose(&mut e, &[]);
            lk::go_on(&mut e);
        }
        if let Some(spell) = other {
            let (who, choices) = lk::card_choice(&mut e);
            assert_eq!(who, lk::P0);
            assert_eq!(choices, [spell]);
            lk::choose(&mut e, &[spell]);
            lk::settle(&mut e);
            assert_eq!(lk::zone_of(&e, spell), Zone::Exile);
        }
        assert!(stack_is_empty(&e));
        assert_eq!(lk::cards_in_hand(&e, lk::P1), hand.len());
        assert!(!e.journal().entries().iter().any(|entry| matches!(
            &entry.event, GameEvent::Revealed { cards, .. } if cards.contains(&land)
        )));
    }
}
