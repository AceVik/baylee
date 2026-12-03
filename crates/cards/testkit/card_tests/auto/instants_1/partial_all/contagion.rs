use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_engine::choice::NumberPrompt;

#[test]
fn contagion_divides_two_counters_without_reassigning_an_illegal_targets_share() {
    let contagion = card_index("433e86ce-df04-4182-bb63-ad2607d67dbd");
    let kind = CounterKind::Minus {
        power: 2,
        toughness: 1,
    };
    for bounce_one in [false, true] {
        let mut engine = lk::game(
            SEED,
            &[swamp(); 5],
            &[island(), serra_angel(), wild_elephant()],
            &[contagion],
            &[unsummon()],
        );
        let angel = lk::obj(&engine, lk::P1, serra_angel());
        let elephant = lk::obj(&engine, lk::P1, wild_elephant());
        cast_from_hand(&mut engine, lk::P0, contagion);
        lk::aim(&mut engine, &[angel, elephant], &[]);
        let Pending::ChooseNumber {
            player,
            min: 1,
            max: 1,
            reason:
                NumberPrompt::DivideCounters {
                    kind: divided_kind, ..
                },
        } = engine.pending()
        else {
            panic!("expected to assign one counter to the first of two targets");
        };
        assert_eq!((*player, *divided_kind), (lk::P0, kind));
        engine.apply(lk::P0, PlayerAction::ChooseNumber(1)).unwrap();
        assert_eq!(counters_on(&engine, angel, kind), 0);
        assert_eq!(counters_on(&engine, elephant, kind), 0);

        if bounce_one {
            engine.apply(lk::P0, PlayerAction::PassPriority).unwrap();
            cast_from_hand(&mut engine, lk::P1, unsummon());
            aim_at(&mut engine, lk::P1, elephant);
        }
        kit::resolve_the_stack(&mut engine, |_, _| None);

        assert_eq!(counters_on(&engine, angel, kind), 1);
        if bounce_one {
            assert_eq!(lk::zone_of(&engine, elephant), Zone::Hand);
        } else {
            assert_eq!(counters_on(&engine, elephant, kind), 1);
        }
    }
}
