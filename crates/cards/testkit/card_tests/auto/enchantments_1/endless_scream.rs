use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_cards_dsl::counters;
use baylee_core::generated::index::{GRIZZLY_BEARS, HILL_GIANT, KARN_S_BASTION, THIEF_OF_BLOOD};

#[test]
fn endless_scream_updates_only_the_enchanted_creatures_power_as_counters_change() {
    let scream = card_index("cde3e29c-31fd-4dce-a008-283bbe90bfc6");
    let p0 = lk::P0;
    let mut engine = lk::game(
        SEED,
        &[GRIZZLY_BEARS, HILL_GIANT, KARN_S_BASTION],
        &[],
        &[scream, THIEF_OF_BLOOD],
        &[],
    );
    let bear = lk::obj(&engine, p0, GRIZZLY_BEARS);
    let giant = lk::obj(&engine, p0, HILL_GIANT);
    lk::float(&mut engine, p0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut engine, p0, scream);
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    aim_at(&mut engine, p0, bear);
    lk::settle(&mut engine);
    let aura = lk::obj(&engine, p0, scream);
    assert_eq!(pt(&engine, bear), (4, 2));
    assert_eq!(pt(&engine, giant), (3, 3));

    lk::float(&mut engine, p0, &[(ManaColor::Colorless, 4)]);
    activate(&mut engine, p0, KARN_S_BASTION, 1);
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::Proliferate,
                ..
            }
        )
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![aura],
            },
        )
        .unwrap();
    lk::settle(&mut engine);
    assert_eq!(
        engine
            .state()
            .object(aura)
            .unwrap()
            .counters
            .get(counters::SCREAM),
        3
    );
    assert_eq!(pt(&engine, bear), (5, 2));
    assert_eq!(pt(&engine, giant), (3, 3));

    lk::float(
        &mut engine,
        p0,
        &[(ManaColor::Colorless, 4), (ManaColor::Black, 2)],
    );
    cast_with_floating(&mut engine, p0, THIEF_OF_BLOOD);
    lk::settle(&mut engine);
    assert_eq!(
        engine
            .state()
            .object(aura)
            .unwrap()
            .counters
            .get(counters::SCREAM),
        0
    );
    assert_eq!(pt(&engine, bear), (2, 2));
    assert_eq!(pt(&engine, giant), (3, 3));
}
