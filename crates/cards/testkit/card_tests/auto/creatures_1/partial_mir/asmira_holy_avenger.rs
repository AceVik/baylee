use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;
use baylee_engine::turn::Step;

#[test]
fn asmira_counts_the_creatures_that_went_to_her_controllers_graveyard() {
    let asmira_card = card_index("a0397f06-d557-4c9f-af89-238ab38ada3e");
    let (controller, opponent) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[
            asmira_card,
            grizzly_bears(),
            island(),
            island(),
            island(),
            island(),
            plains(),
            plains(),
        ],
        &[
            wild_elephant(),
            island(),
            island(),
            island(),
            island(),
            mountain(),
            mountain(),
            mountain(),
        ],
        &[index::CONTROL_MAGIC, index::RAISE_THE_ALARM],
        &[index::CONTROL_MAGIC, index::PYROCLASM, lightning_bolt()],
    );
    let asmira = lk::obj(&engine, controller, asmira_card);
    let bears = lk::obj(&engine, controller, grizzly_bears());
    let elephant = lk::obj(&engine, opponent, wild_elephant());

    tap_all_mana_but(&mut engine, controller, Some(plains()));
    lk::cast_at(
        &mut engine,
        controller,
        index::CONTROL_MAGIC,
        &[elephant],
        &[],
    );
    cast_from_hand(&mut engine, controller, index::RAISE_THE_ALARM);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert_eq!(tokens_of(&engine, controller).len(), 2);

    reach_their_main_phase(&mut engine, opponent);
    tap_all_mana_but(&mut engine, opponent, Some(mountain()));
    lk::cast_at(&mut engine, opponent, index::CONTROL_MAGIC, &[bears], &[]);
    assert_eq!(
        on_battlefield(&engine, opponent, grizzly_bears()),
        Some(bears)
    );
    assert_eq!(
        on_battlefield(&engine, controller, wild_elephant()),
        Some(elephant)
    );

    cast_from_hand(&mut engine, opponent, index::PYROCLASM);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    cast_with_floating(&mut engine, opponent, lightning_bolt());
    aim_at(&mut engine, opponent, elephant);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert_eq!(
        in_graveyard(&engine, controller, grizzly_bears()),
        Some(bears)
    );
    assert_eq!(
        in_graveyard(&engine, opponent, wild_elephant()),
        Some(elephant)
    );
    assert!(tokens_of(&engine, controller).is_empty());
    assert_eq!(counters_on(&engine, asmira, CounterKind::P1P1), 0);

    lk::to_step(&mut engine, opponent, Step::End);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert_eq!(counters_on(&engine, asmira, CounterKind::P1P1), 3);
}
