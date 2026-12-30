//! Putting the top land into play leaves it tapped.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::preset::RULES_REVISION;

#[test]
fn rulik_mons_warren_chief_puts_the_land_in_tapped() {
    let chief = card_index("741dc9c3-1998-4f4c-9c07-6f34fea2bae4");
    for (revision, take) in [(8, true), (RULES_REVISION, true), (RULES_REVISION, false)] {
        let mut e = lk::game_at(revision, SEED, &[chief], &[], &[mountain()], &[]);
        let top = lk::put_on_top(&mut e, lk::P0, mountain());
        let attacker = lk::obj(&e, lk::P0, chief);
        assert!(lk::attackers_offered(&mut e).contains(&attacker));
        e.apply(
            lk::P0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(attacker, Defender::Player(lk::P1))],
            },
        )
        .unwrap();
        lk::go_on(&mut e);
        if !take {
            lk::choose(&mut e, &[]);
            lk::go_on(&mut e);
            assert_eq!(lk::top_of(&e, lk::P0, 1), [top]);
            assert_eq!(lk::token_names(&e, lk::P0).len(), 1);
            assert!(!e.journal().entries().iter().any(|entry| matches!(
                &entry.event,
                baylee_engine::event::GameEvent::Revealed { cards, .. } if cards.contains(&top)
            )));
            continue;
        }
        lk::choose(&mut e, &[top]);
        lk::go_on(&mut e);
        assert_eq!(e.state.object(top).unwrap().zone, Zone::Battlefield);
        assert_eq!(lk::tapped(&e, top), revision >= 9);
        assert!(lk::token_names(&e, lk::P0).is_empty());
    }
}
