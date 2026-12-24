//! `cards/sorceries/mv_3/scout_for_survivors.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::preset::RULES_REVISION;

const P0: PlayerId = PlayerId::new(0);

fn scout_for_survivors() -> CardIndex {
    card_index("5a367c9c-9a7f-4587-aa05-c0fba46ed838")
}

fn grizzly_bears() -> CardIndex {
    card_index("14c8f55d-d177-4c25-a931-ebeb9e6062a0")
}

fn savannah_lions() -> CardIndex {
    card_index("60ba93eb-39e6-4af2-9c66-cd38f72daff2")
}

/// "Return up to three target creature cards ... Put a +1/+1 counter on each
/// of them": both come back at once and both get theirs (CR 400.7j).
/// `COMPAT(rules_revision 7)`: at revision 6 neither did, before it they
/// entered one after the other.
#[test]
fn scout_for_survivors_puts_a_counter_on_each_card_it_returned() {
    for (revision, counters) in [(5, 1), (6, 0), (RULES_REVISION, 1)] {
        let back = [grizzly_bears(), savannah_lions()];
        let mut engine = Duel::new(SEED, plains())
            .at_revision(revision)
            .battlefield(0, &[&[plains(); 3][..], &back].concat())
            .hand(0, &[scout_for_survivors()])
            .start();
        keep_mulligans(&mut engine);
        reach_main_phase(&mut engine, P0);
        let dead = back.map(|card| on_battlefield(&engine, P0, card).expect("dealt"));
        bury(&mut engine, &dead);
        engine.refresh_offer();
        cast_from_hand(&mut engine, P0, scout_for_survivors());
        // A limit on the total asks for one target after another.
        for card in dead {
            engine
                .apply(
                    P0,
                    PlayerAction::ChooseObjects {
                        objects: vec![card],
                    },
                )
                .expect("two cards of total mana value 3");
        }
        pass_until(&mut engine, stack_is_empty);
        for card in back {
            let card = on_battlefield(&engine, P0, card).expect("returned");
            assert_eq!(
                counters_on(&engine, card, CounterKind::P1P1),
                counters,
                "at revision {revision}"
            );
        }
    }
}
