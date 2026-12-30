//! The escape price, four exiles, the entry counter and the outlaw returned.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::preset::RULES_REVISION;

#[test]
fn charred_graverobber_escapes_for_three_and_two_black() {
    let card = card_index("960cff3b-678c-404e-a643-ac5e91e6b50c");
    for (revision, cheap) in [(8, true), (RULES_REVISION, false)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[],
            &[card, card, island(), island(), island(), island()],
            &[],
        );
        let source = hand_to_graveyard(&mut e, lk::P0, card);
        let outlaw = hand_to_graveyard(&mut e, lk::P0, card);
        let payment = [island(); 4].map(|c| hand_to_graveyard(&mut e, lk::P0, c));
        lk::float(
            &mut e,
            lk::P0,
            &[(ManaColor::Colorless, 3), (ManaColor::Black, 1)],
        );
        let Pending::Priority { legal, .. } = e.pending() else {
            panic!("expected priority")
        };
        assert_eq!(legal.castable.contains(&source), cheap);
        if !cheap {
            lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
        }
        e.apply(lk::P0, PlayerAction::CastSpell { card: source })
            .unwrap();
        if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
            let mode = choose_cast_kind(&e, CastModeKind::Escape);
            e.apply(lk::P0, PlayerAction::ChooseMode(mode)).unwrap();
        }
        assert!(
            matches!(e.pending(),Pending::ChooseCards{min:4,max:4,options,..} if !options.contains(&source))
        );
        lk::choose(&mut e, &payment);
        assert_eq!(lk::pool_total(&e, lk::P0), 0);
        assert!(payment.iter().all(|id| lk::zone_of(&e, *id) == Zone::Exile));
        lk::go_on(&mut e);
        lk::aim(&mut e, &[outlaw], &[]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, outlaw), Zone::Hand);
        assert_eq!(counters_on(&e, source, CounterKind::P1P1), 1);
    }
}
